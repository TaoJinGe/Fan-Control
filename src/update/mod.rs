//! GitHub Releases 更新检查（唯一官方渠道）。
//!
//! 只读取 `https://api.github.com/repos/TaoJinGe/Fan-Control/releases/latest`，
//! 仅接受非草稿、非预发布的正式版本；版本比较使用 SemVer 数值核心。
//! 资产下载与校验见 `download`，启动安装器见 `install`。

pub mod download;
pub mod install;
pub mod verify;

use std::fmt;
use std::io::Read;
use std::time::Duration;

use serde::Deserialize;

pub use download::{download_and_verify, VerifiedInstaller};
pub use install::launch_installer;
pub use verify::{parse_sha256sums, sha256_file, sha256_hex, verify_authenticode, SignatureStatus};

pub const OWNER: &str = "TaoJinGe";
pub const REPO: &str = "Fan-Control";
pub const DEFAULT_API_URL: &str =
    "https://api.github.com/repos/TaoJinGe/Fan-Control/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/TaoJinGe/Fan-Control/releases";
pub const USER_AGENT: &str = concat!("Fan-Control/", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn parse_core(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if part.len() > 1 && part.starts_with('0') {
        return None;
    }
    part.parse::<u64>().ok()
}

/// 严格解析正式版本标签；带预发布/构建元数据或被拒绝。
pub fn parse_stable_tag(tag: &str) -> Result<SemVer, String> {
    let trimmed = tag.trim();
    if trimmed.is_empty() {
        return Err("版本标签为空".to_string());
    }
    let body = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    if body.contains('-') || body.contains('+') || body.contains(char::is_whitespace) {
        return Err(format!("不是正式语义化版本标签：{tag}"));
    }
    let parts: Vec<&str> = body.split('.').collect();
    if parts.len() != 3 {
        return Err(format!("不是 MAJOR.MINOR.PATCH 版本标签：{tag}"));
    }
    let major = parse_core(parts[0]).ok_or_else(|| format!("主版本号无效：{tag}"))?;
    let minor = parse_core(parts[1]).ok_or_else(|| format!("次版本号无效：{tag}"))?;
    let patch = parse_core(parts[2]).ok_or_else(|| format!("修订版本号无效：{tag}"))?;
    Ok(SemVer {
        major,
        minor,
        patch,
    })
}

pub fn current_version() -> SemVer {
    parse_stable_tag(env!("CARGO_PKG_VERSION")).unwrap_or(SemVer {
        major: 0,
        minor: 0,
        patch: 0,
    })
}

#[derive(Clone, Debug)]
pub struct AssetInfo {
    pub name: String,
    pub size: u64,
    pub download_url: String,
}

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub tag: String,
    pub version: SemVer,
    pub name: String,
    pub notes: String,
    pub html_url: String,
    pub published_at: String,
    pub installer: Option<AssetInfo>,
    pub checksums: Option<AssetInfo>,
    pub assets: Vec<AssetInfo>,
}

impl ReleaseInfo {
    /// 官方下载前缀：`https://github.com/TaoJinGe/Fan-Control/releases/download/<tag>/`。
    pub fn official_download_prefix(&self) -> String {
        format!(
            "https://github.com/{OWNER}/{REPO}/releases/download/{}/",
            self.tag
        )
    }

    /// 安装包期望文件名。
    pub fn installer_name(&self) -> String {
        format!("Fan-Control-Setup-{}.exe", self.version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    /// GitHub 返回 404：尚无正式 Release。
    NoRelease,
    Http(u16),
    Network(String),
    Parse(String),
    NoInstaller(String),
    InvalidAsset(String),
    Checksum(String),
    Signature(String),
    Io(String),
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UpdateError::NoRelease => f.write_str("尚无正式发布的版本"),
            UpdateError::Http(code) => {
                write!(f, "GitHub API 返回 HTTP {code}（可能触发限流或仓库不可用）")
            }
            UpdateError::Network(msg) => write!(f, "网络请求失败：{msg}"),
            UpdateError::Parse(msg) => write!(f, "GitHub Release 数据无效：{msg}"),
            UpdateError::NoInstaller(msg) => write!(f, "该版本没有可用的安装包：{msg}"),
            UpdateError::InvalidAsset(msg) => write!(f, "更新资产未通过来源校验：{msg}"),
            UpdateError::Checksum(msg) => write!(f, "更新包校验失败：{msg}"),
            UpdateError::Signature(msg) => write!(f, "更新包签名校验失败：{msg}"),
            UpdateError::Io(msg) => write!(f, "本地文件操作失败：{msg}"),
        }
    }
}

impl std::error::Error for UpdateError {}

#[derive(Debug, Deserialize)]
struct RawRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<RawAsset>,
}

#[derive(Debug, Deserialize)]
struct RawAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

fn valid_asset_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['/', '\\'])
        && !name.contains("..")
        && !name.chars().any(char::is_whitespace)
}

/// 资产 URL 必须是本项目、同 tag 的 GitHub Release 下载地址，且文件名一致。
pub fn validate_asset_url(asset: &AssetInfo, tag: &str) -> Result<(), UpdateError> {
    if !valid_asset_name(&asset.name) {
        return Err(UpdateError::InvalidAsset(format!(
            "资产文件名不安全：{}",
            asset.name
        )));
    }
    let prefix = format!("https://github.com/{OWNER}/{REPO}/releases/download/{tag}/");
    if !asset.download_url.starts_with(&prefix) {
        return Err(UpdateError::InvalidAsset(format!(
            "{} 不是官方 Release 资产地址",
            asset.name
        )));
    }
    let suffix = &asset.download_url[prefix.len()..];
    if suffix != asset.name {
        return Err(UpdateError::InvalidAsset(format!(
            "{} 的下载地址文件名不匹配",
            asset.name
        )));
    }
    Ok(())
}

/// 解析 GitHub `/releases/latest` 返回的 JSON。拒绝草稿/预发布/非法标签。
pub fn parse_release(json: &str) -> Result<ReleaseInfo, UpdateError> {
    let raw: RawRelease =
        serde_json::from_str(json).map_err(|e| UpdateError::Parse(e.to_string()))?;
    if raw.draft || raw.prerelease {
        return Err(UpdateError::Parse(
            "latest Release 不应为草稿或预发布版本".to_string(),
        ));
    }
    let version = parse_stable_tag(&raw.tag_name)
        .map_err(|e| UpdateError::Parse(format!("{e}（仅接受正式版本）")))?;
    let assets: Vec<AssetInfo> = raw
        .assets
        .into_iter()
        .map(|a| AssetInfo {
            name: a.name,
            size: a.size,
            download_url: a.browser_download_url,
        })
        .collect();
    let expected_installer = format!("Fan-Control-Setup-{version}.exe");
    let installer = assets
        .iter()
        .find(|a| a.name == expected_installer && validate_asset_url(a, &raw.tag_name).is_ok())
        .cloned();
    let checksums = assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt" && validate_asset_url(a, &raw.tag_name).is_ok())
        .cloned();
    Ok(ReleaseInfo {
        tag: raw.tag_name,
        version,
        name: raw
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("Fan-Control v{version}")),
        notes: raw.body.unwrap_or_default(),
        html_url: raw.html_url,
        published_at: raw.published_at.unwrap_or_default(),
        installer,
        checksums,
        assets,
    })
}

#[derive(Clone, Debug)]
pub struct CheckOutcome {
    pub current: SemVer,
    pub latest: ReleaseInfo,
    /// 最新正式版本是否高于当前版本。
    pub available: bool,
    /// 是否同时具备可校验的安装包与 SHA256SUMS.txt。
    pub installable: bool,
}

/// 通过 GitHub Releases 检查最新正式版本。
pub struct UpdateClient {
    pub api_url: String,
    pub timeout: Duration,
}

impl Default for UpdateClient {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_API_URL.to_string(),
            timeout: Duration::from_secs(15),
        }
    }
}

impl UpdateClient {
    pub fn get_json_limited(
        &self,
        url: &str,
        limit: u64,
        accept: &str,
    ) -> Result<String, UpdateError> {
        let agent = ureq::AgentBuilder::new().timeout(self.timeout).build();
        let response = agent
            .get(url)
            .set("Accept", accept)
            .set("User-Agent", USER_AGENT)
            .set("X-GitHub-Api-Version", "2022-11-28")
            .call()
            .map_err(map_ureq_error)?;
        read_text_limited(response.into_reader(), limit)
    }

    pub fn check(&self) -> Result<CheckOutcome, UpdateError> {
        let text =
            self.get_json_limited(&self.api_url, 1024 * 1024, "application/vnd.github+json")?;
        let latest = parse_release(&text)?;
        let current = current_version();
        let available = latest.version > current;
        let installable = latest.installer.is_some() && latest.checksums.is_some();
        Ok(CheckOutcome {
            current,
            latest,
            available,
            installable,
        })
    }
}

fn read_text_limited(reader: impl Read, limit: u64) -> Result<String, UpdateError> {
    let mut buf = String::new();
    reader
        .take(limit + 1)
        .read_to_string(&mut buf)
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    if buf.len() as u64 > limit {
        return Err(UpdateError::Parse(format!("响应体超过 {} 字节上限", limit)));
    }
    Ok(buf)
}

pub(crate) fn map_ureq_error(err: ureq::Error) -> UpdateError {
    match err {
        ureq::Error::Status(404, _) => UpdateError::NoRelease,
        ureq::Error::Status(code, _) => UpdateError::Http(code),
        ureq::Error::Transport(t) => UpdateError::Network(t.to_string()),
    }
}

#[cfg(test)]
mod tests;
