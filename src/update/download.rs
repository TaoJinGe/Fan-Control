//! 下载更新安装程序：流式进度、大小与 SHA-256 校验、签名状态检查、原子落盘。
//!
//! 失败时删除 `.part` 临时文件并返回错误；只有完整通过校验的安装包才会
//! 以 `VerifiedInstaller` 交给启动逻辑。

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::verify::{
    find_checksum, parse_sha256sums, sha256_hex, verify_authenticode, SignatureStatus,
};
use super::{map_ureq_error, AssetInfo, ReleaseInfo, SemVer, UpdateError, USER_AGENT};

#[derive(Clone, Debug)]
pub struct VerifiedInstaller {
    pub path: PathBuf,
    pub file_name: String,
    pub version: SemVer,
    pub tag: String,
    pub sha256: String,
    pub size: u64,
    pub signature: SignatureStatus,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .build()
}

fn read_text_limited(reader: impl Read, limit: u64) -> Result<String, UpdateError> {
    let mut text = String::new();
    reader
        .take(limit + 1)
        .read_to_string(&mut text)
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    if text.len() as u64 > limit {
        return Err(UpdateError::Checksum(format!(
            "校验文件超过 {limit} 字节上限"
        )));
    }
    Ok(text)
}

fn validate_with_prefix(asset: &AssetInfo, prefix: &str) -> Result<(), UpdateError> {
    if asset.name.is_empty()
        || asset.name.contains(['/', '\\'])
        || asset.name.contains("..")
        || asset.name.chars().any(char::is_whitespace)
    {
        return Err(UpdateError::InvalidAsset(format!(
            "资产文件名不安全：{}",
            asset.name
        )));
    }
    if !asset.download_url.starts_with(prefix) {
        return Err(UpdateError::InvalidAsset(format!(
            "{} 不是允许的发布源地址",
            asset.name
        )));
    }
    if asset.download_url[prefix.len()..] != asset.name {
        return Err(UpdateError::InvalidAsset(format!(
            "{} 的下载地址与文件名不一致",
            asset.name
        )));
    }
    Ok(())
}

/// 下载并校验更新安装包（官方 GitHub Releases 来源）。
pub fn download_and_verify(
    release: &ReleaseInfo,
    dest_dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<VerifiedInstaller, UpdateError> {
    let prefix = release.official_download_prefix();
    download_and_verify_with_prefix(release, dest_dir, &prefix, progress)
}

/// 可注入可信前缀的内部实现：生产调用只传官方 Release 前缀；测试用本地
/// HTTP 夹具验证完整流程。下载前的 URL 校验与前缀严格绑定。
pub(crate) fn download_and_verify_with_prefix(
    release: &ReleaseInfo,
    dest_dir: &Path,
    trusted_prefix: &str,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<VerifiedInstaller, UpdateError> {
    if !trusted_prefix.ends_with('/') {
        return Err(UpdateError::InvalidAsset(
            "可信下载前缀必须以 / 结尾".to_string(),
        ));
    }
    let installer = release
        .installer
        .as_ref()
        .ok_or_else(|| UpdateError::NoInstaller(format!("v{} 未提供安装包", release.version)))?;
    let checksums = release
        .checksums
        .as_ref()
        .ok_or_else(|| UpdateError::NoInstaller("Release 未提供 SHA256SUMS.txt".to_string()))?;
    validate_with_prefix(installer, trusted_prefix)?;
    validate_with_prefix(checksums, trusted_prefix)?;
    if installer.name != release.installer_name() {
        return Err(UpdateError::NoInstaller(format!(
            "安装包文件名 {} 与版本 {} 不匹配",
            installer.name, release.version
        )));
    }

    fs::create_dir_all(dest_dir).map_err(|e| UpdateError::Io(format!("创建更新目录失败：{e}")))?;
    let agent = agent();

    // 1) 同一 Release 的 SHA256SUMS.txt
    let sums_response = agent
        .get(&checksums.download_url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(map_ureq_error)?;
    let sums_text = read_text_limited(sums_response.into_reader(), 128 * 1024)?;
    let sums = parse_sha256sums(&sums_text)?;
    let expected_hash = find_checksum(&sums, &installer.name)
        .ok_or_else(|| {
            UpdateError::Checksum(format!("SHA256SUMS.txt 中没有 {} 的校验和", installer.name))
        })?
        .to_string();

    // 2) 流式下载到 .part 并同步计算 SHA-256
    let final_path = dest_dir.join(&installer.name);
    let part_path = dest_dir.join(format!("{}.part", installer.name));
    let _ = fs::remove_file(&part_path);

    let result = (|| -> Result<VerifiedInstaller, UpdateError> {
        let response = agent
            .get(&installer.download_url)
            .set("User-Agent", USER_AGENT)
            .call()
            .map_err(map_ureq_error)?;
        let header_len = response
            .header("Content-Length")
            .and_then(|v| v.trim().parse::<u64>().ok());
        let total = if installer.size > 0 {
            installer.size
        } else {
            header_len.unwrap_or(0)
        };
        let mut reader = response.into_reader();
        let mut file = File::create(&part_path)
            .map_err(|e| UpdateError::Io(format!("创建下载临时文件失败：{e}")))?;
        let mut hasher = Sha256::new();
        let mut received: u64 = 0;
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| UpdateError::Network(format!("读取下载数据失败：{e}")))?;
            if n == 0 {
                break;
            }
            received += n as u64;
            if installer.size > 0 && received > installer.size {
                return Err(UpdateError::Checksum(format!(
                    "下载内容超过 Release 声明的大小 {} 字节",
                    installer.size
                )));
            }
            file.write_all(&buf[..n])
                .map_err(|e| UpdateError::Io(format!("写入下载文件失败：{e}")))?;
            hasher.update(&buf[..n]);
            progress(received, total);
        }
        file.flush()
            .map_err(|e| UpdateError::Io(format!("刷新下载文件失败：{e}")))?;
        file.sync_all()
            .map_err(|e| UpdateError::Io(format!("同步下载文件失败：{e}")))?;
        drop(file);

        if installer.size > 0 && received != installer.size {
            return Err(UpdateError::Checksum(format!(
                "下载大小 {} 与 Release 声明 {} 不一致",
                received, installer.size
            )));
        }
        if header_len.is_some() && total != 0 && received != total {
            return Err(UpdateError::Checksum(format!(
                "下载大小 {} 与 Content-Length {} 不一致",
                received, total
            )));
        }
        let actual_hash = hasher.finalize();
        let actual_hex = hex_of(&actual_hash);
        if !actual_hex.eq_ignore_ascii_case(&expected_hash) {
            return Err(UpdateError::Checksum(format!(
                "SHA-256 不匹配：期望 {expected_hash}，实际 {actual_hex}"
            )));
        }

        if final_path.exists() {
            fs::remove_file(&final_path)
                .map_err(|e| UpdateError::Io(format!("清理旧更新包失败：{e}")))?;
        }
        fs::rename(&part_path, &final_path)
            .map_err(|e| UpdateError::Io(format!("保存更新包失败：{e}")))?;

        // 3) 可信性：有效签名放行；无签名放行但如实标注；无效签名必须拒绝。
        let signature = verify_authenticode(&final_path);
        if let SignatureStatus::Invalid(code) = signature {
            let _ = fs::remove_file(&final_path);
            return Err(UpdateError::Signature(format!(
                "安装包带有无效的 Authenticode 签名（0x{:08X}）",
                code as u32
            )));
        }
        Ok(VerifiedInstaller {
            path: final_path.clone(),
            file_name: installer.name.clone(),
            version: release.version,
            tag: release.tag.clone(),
            sha256: actual_hex,
            size: received,
            signature,
        })
    })();

    if result.is_err() {
        let _ = fs::remove_file(&part_path);
    }
    result
}

fn hex_of(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// 供测试/CLI 使用：计算内存数据的哈希（与 sha256_hex 等价）。
pub fn hash_bytes(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}
