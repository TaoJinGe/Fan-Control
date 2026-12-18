//! 更新包的完整性（SHA-256）与签名状态校验辅助。

use std::ffi::c_void;
use std::fs::File;
use std::io::Read;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use sha2::{Digest, Sha256};
use windows_sys::Win32::Security::WinTrust::{
    WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE,
    WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
};

use super::UpdateError;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn sha256_file(path: &Path) -> Result<String, UpdateError> {
    let mut file = File::open(path).map_err(|e| UpdateError::Io(format!("打开文件失败：{e}")))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| UpdateError::Io(format!("读取文件失败：{e}")))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    Ok(out)
}

/// 解析 `sha256sum` 风格文本：`<64 hex>  <filename>`（兼容 `*filename`、单空格、CRLF）。
pub fn parse_sha256sums(text: &str) -> Result<Vec<(String, String)>, UpdateError> {
    let mut out = Vec::new();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        let hash = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim_start();
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(UpdateError::Checksum(format!(
                "SHA256SUMS.txt 第 {} 行格式无效",
                lineno + 1
            )));
        }
        let name = rest.trim_start_matches('*').trim();
        if name.is_empty() {
            return Err(UpdateError::Checksum(format!(
                "SHA256SUMS.txt 第 {} 行缺少文件名",
                lineno + 1
            )));
        }
        out.push((hash.to_ascii_lowercase(), name.to_string()));
    }
    if out.is_empty() {
        return Err(UpdateError::Checksum("SHA256SUMS.txt 为空".to_string()));
    }
    Ok(out)
}

/// 从校验和列表里精确匹配文件名（大小写不敏感），返回小写十六进制哈希。
pub fn find_checksum<'a>(sums: &'a [(String, String)], name: &str) -> Option<&'a str> {
    sums.iter()
        .find(|(_, candidate)| candidate.eq_ignore_ascii_case(name))
        .map(|(hash, _)| hash.as_str())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureStatus {
    /// Authenticode 签名有效且受信任。
    Valid,
    /// 文件没有数字签名（本项目当前构建的真实状态）。
    Unsigned,
    /// 文件带签名但验证失败（必须拒绝）。
    Invalid(i32),
}

impl SignatureStatus {
    pub fn is_invalid(self) -> bool {
        matches!(self, SignatureStatus::Invalid(_))
    }

    pub fn label(self) -> &'static str {
        match self {
            SignatureStatus::Valid => "valid",
            SignatureStatus::Unsigned => "unsigned",
            SignatureStatus::Invalid(_) => "invalid",
        }
    }
}

const TRUST_E_NOSIGNATURE: i32 = 0x800B0100u32 as i32;
const TRUST_E_SUBJECT_FORM_UNKNOWN: i32 = 0x800B0003u32 as i32;
const TRUST_E_PROVIDER_UNKNOWN: i32 = 0x800B0001u32 as i32;
const TRUST_E_EXPLICIT_DISTRUST: i32 = 0x800B0111u32 as i32;
const TRUST_E_SUBJECT_NOT_TRUSTED: i32 = 0x800B0004u32 as i32;

/// 调用 WinVerifyTrust 检查 Authenticode 签名状态（不联网吊销检查）。
/// 无签名返回 `Unsigned`（由上层结合官方 Release + SHA-256 决定是否继续）；
/// 有签名但不受信任返回 `Invalid(code)`，调用方必须拒绝执行。
pub fn verify_authenticode(path: &Path) -> SignatureStatus {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let mut file_info = WINTRUST_FILE_INFO {
            cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: wide.as_ptr(),
            hFile: std::ptr::null_mut(),
            pgKnownSubject: std::ptr::null_mut(),
        };
        let mut data: WINTRUST_DATA = std::mem::zeroed();
        data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous.pFile = &mut file_info;
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        data.dwProvFlags = WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let result = WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            &mut data as *mut WINTRUST_DATA as *mut c_void,
        );
        // 释放 WinVerifyTrust 分配的验证状态。
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        let _ = WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            &mut data as *mut WINTRUST_DATA as *mut c_void,
        );
        match result {
            0 => SignatureStatus::Valid,
            TRUST_E_NOSIGNATURE | TRUST_E_SUBJECT_FORM_UNKNOWN | TRUST_E_PROVIDER_UNKNOWN => {
                SignatureStatus::Unsigned
            }
            TRUST_E_EXPLICIT_DISTRUST | TRUST_E_SUBJECT_NOT_TRUSTED => {
                SignatureStatus::Invalid(result)
            }
            code => SignatureStatus::Invalid(code),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_hex_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn parses_sha256sums_variants() {
        let h = "a".repeat(64);
        let h2 = "B".repeat(64);
        let text = format!("{h}  Fan-Control-Setup-0.2.0.exe\r\n{h2} *SHA256SUMS.txt\n\n");
        let sums = parse_sha256sums(&text).unwrap();
        assert_eq!(sums.len(), 2);
        assert_eq!(sums[0].0, h);
        assert_eq!(sums[1].0, h2.to_ascii_lowercase());
        assert_eq!(sums[1].1, "SHA256SUMS.txt");
        assert_eq!(
            find_checksum(&sums, "fan-control-setup-0.2.0.exe"),
            Some(h.as_str())
        );
        assert_eq!(find_checksum(&sums, "missing.exe"), None);
    }

    #[test]
    fn rejects_malformed_checksums() {
        assert!(parse_sha256sums("").is_err());
        assert!(parse_sha256sums("xyz  file.exe").is_err());
        assert!(parse_sha256sums(&"a".repeat(64)).is_err());
        assert!(parse_sha256sums(&format!("{} file.exe", "a".repeat(63))).is_err());
    }

    #[test]
    fn authenticode_reports_unsigned_or_valid_but_never_panics() {
        // 本构建的测试可执行文件本身：没有签名时应为 Unsigned；若系统环境给
        // 测试产物附了签名，也应为 Valid。绝不接受 Invalid 以外导致 panic。
        let exe = std::env::current_exe().unwrap();
        let status = verify_authenticode(&exe);
        assert!(
            matches!(status, SignatureStatus::Unsigned | SignatureStatus::Valid),
            "unexpected signature status for test exe: {status:?}"
        );
    }
}
