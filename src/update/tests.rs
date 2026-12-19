use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::download::download_and_verify_with_prefix;
use super::install::launch_installer;
use super::verify::sha256_file;
use super::*;

struct FixtureServer {
    base: String,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl FixtureServer {
    fn start(files: HashMap<String, Vec<u8>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        let files = Arc::new(files);
        let join = thread::spawn(move || {
            while !stop_thread.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => handle_request(&mut stream, &files),
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            base: format!("http://{addr}"),
            stop,
            join: Some(join),
        }
    }

    fn prefix(&self, tag: &str) -> String {
        format!(
            "{}/TaoJinGe/Fan-Control/releases/download/{tag}/",
            self.base
        )
    }
}

impl Drop for FixtureServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn handle_request(stream: &mut TcpStream, files: &HashMap<String, Vec<u8>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut raw = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&buf[..n]);
                if raw.windows(4).any(|w| w == b"\r\n\r\n") || raw.len() > 16 * 1024 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let request = String::from_utf8_lossy(&raw);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let (status, body) = match files.get(path) {
        Some(body) => ("200 OK", body.clone()),
        None => ("404 Not Found", b"not found".to_vec()),
    };
    let headers = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(headers.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
}

fn installer_name() -> &'static str {
    "Fan-Control-Setup-0.2.0.exe"
}

/// 构造一个 ReleaseInfo，其资产 URL 指向本地夹具服务器。
fn release_for(server: &FixtureServer, installer_size: u64) -> ReleaseInfo {
    let tag = "v0.2.0";
    let prefix = server.prefix(tag);
    ReleaseInfo {
        tag: tag.to_string(),
        version: SemVer {
            major: 0,
            minor: 2,
            patch: 0,
        },
        name: "Fan-Control v0.2.0".to_string(),
        notes: "更新说明".to_string(),
        html_url: "https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.2.0".to_string(),
        published_at: "2026-12-18T00:00:00Z".to_string(),
        installer: Some(AssetInfo {
            name: installer_name().to_string(),
            size: installer_size,
            download_url: format!("{prefix}{}", installer_name()),
        }),
        checksums: Some(AssetInfo {
            name: "SHA256SUMS.txt".to_string(),
            size: 80,
            download_url: format!("{prefix}SHA256SUMS.txt"),
        }),
        assets: Vec::new(),
    }
}

fn server_files(body: &[u8], checksum_hex: &str, checksum_name: &str) -> HashMap<String, Vec<u8>> {
    let tag = "v0.2.0";
    let dir = format!("/TaoJinGe/Fan-Control/releases/download/{tag}");
    [
        (format!("{dir}/{}", installer_name()), body.to_vec()),
        (
            format!("{dir}/SHA256SUMS.txt"),
            format!("{checksum_hex}  {checksum_name}\n").into_bytes(),
        ),
    ]
    .into_iter()
    .collect()
}

#[test]
fn parses_only_stable_semver() {
    assert_eq!(
        parse_stable_tag("v1.2.3").unwrap(),
        SemVer {
            major: 1,
            minor: 2,
            patch: 3
        }
    );
    assert_eq!(
        parse_stable_tag(env!("CARGO_PKG_VERSION")).unwrap(),
        current_version()
    );
    assert!(parse_stable_tag("v1.2").is_err());
    assert!(parse_stable_tag("v1.2.3-beta.1").is_err());
    assert!(parse_stable_tag("v01.2.3").is_err());
    assert!(parse_stable_tag("release-1").is_err());
    assert!(parse_stable_tag("v1.2.3+build").is_err());
    let older = parse_stable_tag("0.2.0").unwrap();
    let newer = parse_stable_tag("0.2.1").unwrap();
    let major = parse_stable_tag("1.0.0").unwrap();
    assert!(newer > older, "补丁版本必须按数值比较");
    assert!(major > newer, "主版本必须大于任意 0.x 版本");
}

#[test]
fn release_json_requires_official_asset_urls() {
    let json = r###"{
        "tag_name": "v0.2.0",
        "name": "Fan-Control v0.2.0",
        "body": "## 更新内容\n- 改进",
        "html_url": "https://github.com/TaoJinGe/Fan-Control/releases/tag/v0.2.0",
        "published_at": "2026-12-18T00:00:00Z",
        "draft": false,
        "prerelease": false,
        "assets": [
            {"name": "Fan-Control-Setup-0.2.0.exe", "size": 1234, "browser_download_url": "https://github.com/TaoJinGe/Fan-Control/releases/download/v0.2.0/Fan-Control-Setup-0.2.0.exe"},
            {"name": "SHA256SUMS.txt", "size": 70, "browser_download_url": "https://github.com/TaoJinGe/Fan-Control/releases/download/v0.2.0/SHA256SUMS.txt"},
            {"name": "evil.exe", "size": 1, "browser_download_url": "https://evil.example/Fan-Control-Setup-0.2.0.exe"}
        ]
    }"###;
    let info = parse_release(json).unwrap();
    assert_eq!(info.version.to_string(), "0.2.0");
    assert_eq!(info.name, "Fan-Control v0.2.0");
    assert!(info.notes.contains("改进"));
    assert!(info.installer.is_some());
    assert!(info.checksums.is_some());
    assert_eq!(info.assets.len(), 3);

    let bad_url = json.replace(
        "https://github.com/TaoJinGe/Fan-Control/releases/download/v0.2.0/Fan-Control-Setup-0.2.0.exe",
        "https://evil.example/Fan-Control-Setup-0.2.0.exe",
    );
    // 非法 URL 的资产不会被当作可安装包（即使同名）。
    let info = parse_release(&bad_url).unwrap();
    assert!(info.installer.is_none());

    let prerelease = json.replace("\"prerelease\": false", "\"prerelease\": true");
    assert!(parse_release(&prerelease).is_err());
    let draft = json.replace("\"draft\": false", "\"draft\": true");
    assert!(parse_release(&draft).is_err());
    let unstable = json.replace("v0.2.0", "v0.2.0-rc.1");
    assert!(parse_release(&unstable).is_err());
}

#[test]
fn download_success_reports_progress_and_verifies_hash() {
    let body = b"MZ fake installer payload for checksum test".to_vec();
    let hash = sha256_hex(&body);
    let server = FixtureServer::start(server_files(&body, &hash, installer_name()));
    let release = release_for(&server, body.len() as u64);
    let dir = tempfile::tempdir().unwrap();
    let mut events = Vec::new();
    let mut progress = |received: u64, total: u64| events.push((received, total));
    let verified = download_and_verify_with_prefix(
        &release,
        dir.path(),
        &server.prefix(&release.tag),
        &mut progress,
    )
    .unwrap();
    assert_eq!(verified.version.to_string(), "0.2.0");
    assert_eq!(verified.size, body.len() as u64);
    assert_eq!(verified.sha256, hash);
    assert_eq!(sha256_file(&verified.path).unwrap(), hash);
    assert!(verified.path.exists());
    assert!(!dir.path().join("Fan-Control-Setup-0.2.0.exe.part").exists());
    assert!(!events.is_empty());
    assert_eq!(
        events.last().copied(),
        Some((body.len() as u64, body.len() as u64))
    );
    // 此测试载荷不是有效签名的 PE；签名状态必须被如实记录，不得谎报 Valid。
    assert_ne!(verified.signature, SignatureStatus::Valid);
}

#[test]
fn download_hash_mismatch_is_rejected_and_cleans_up() {
    let body = b"tampered installer payload".to_vec();
    let wrong = "0".repeat(64);
    let server = FixtureServer::start(server_files(&body, &wrong, installer_name()));
    let release = release_for(&server, body.len() as u64);
    let dir = tempfile::tempdir().unwrap();
    let err = download_and_verify_with_prefix(
        &release,
        dir.path(),
        &server.prefix(&release.tag),
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(matches!(err, UpdateError::Checksum(_)), "{err:?}");
    assert!(!dir.path().join(installer_name()).exists());
    assert!(!dir
        .path()
        .join(format!("{}.part", installer_name()))
        .exists());
}

#[test]
fn download_size_mismatch_is_rejected() {
    let body = b"short body".to_vec();
    let hash = sha256_hex(&body);
    let server = FixtureServer::start(server_files(&body, &hash, installer_name()));
    let release = release_for(&server, 999_999);
    let dir = tempfile::tempdir().unwrap();
    let err = download_and_verify_with_prefix(
        &release,
        dir.path(),
        &server.prefix(&release.tag),
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(matches!(err, UpdateError::Checksum(_)), "{err:?}");
    assert!(!dir.path().join(installer_name()).exists());
    assert!(!dir
        .path()
        .join(format!("{}.part", installer_name()))
        .exists());
}

#[test]
fn download_rejects_untrusted_prefix() {
    let body = b"payload".to_vec();
    let hash = sha256_hex(&body);
    let server = FixtureServer::start(server_files(&body, &hash, installer_name()));
    let release = release_for(&server, body.len() as u64);
    let dir = tempfile::tempdir().unwrap();
    let err = download_and_verify_with_prefix(
        &release,
        dir.path(),
        "https://evil.example/releases/download/v0.2.0/",
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(matches!(err, UpdateError::InvalidAsset(_)), "{err:?}");
    assert!(!dir.path().join(installer_name()).exists());
}

#[test]
fn download_rejects_checksums_without_installer_entry() {
    let body = b"payload".to_vec();
    let other = "a".repeat(64);
    let server = FixtureServer::start(server_files(&body, &other, "other.exe"));
    let release = release_for(&server, body.len() as u64);
    let dir = tempfile::tempdir().unwrap();
    let err = download_and_verify_with_prefix(
        &release,
        dir.path(),
        &server.prefix(&release.tag),
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(matches!(err, UpdateError::Checksum(_)), "{err:?}");
}

#[test]
fn launch_refuses_tampered_file_before_shell_execute() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(installer_name());
    std::fs::write(&path, b"not the verified bytes").unwrap();
    let verified = VerifiedInstaller {
        path: path.clone(),
        file_name: installer_name().to_string(),
        version: SemVer {
            major: 0,
            minor: 2,
            patch: 0,
        },
        tag: "v0.2.0".to_string(),
        sha256: "0".repeat(64),
        size: std::fs::metadata(&path).unwrap().len(),
        signature: SignatureStatus::Unsigned,
    };
    let err = launch_installer(&verified).unwrap_err();
    assert!(matches!(err, UpdateError::Checksum(_)), "{err:?}");
}
