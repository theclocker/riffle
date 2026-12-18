//! Finds a newer Riffle on GitHub and fetches its installer.
//!
//! The check reads the public `releases/latest` endpoint of the project's
//! repository: no account, token or personal data is sent, only a
//! `User-Agent` naming the app and its version. Requests go through the
//! system's `curl` (Windows 10 and 11 ship it in `System32`; macOS and Linux
//! have it too), so the build pulls in no TLS stack or C code. A downloaded
//! installer is checked against the size and SHA-256 digest GitHub publishes
//! for the file before it is run.

use std::fmt;
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use thiserror::Error;

/// The repository whose releases are checked.
pub(crate) const REPOSITORY: &str = "theclocker/riffle";

/// Sent with every request so GitHub can tell the app's traffic apart.
const USER_AGENT: &str = concat!("Riffle/", env!("CARGO_PKG_VERSION"));

/// A `major.minor.patch` version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    /// Parses `1.2.3`, `v1.2` or `1.2.3-beta` (the suffix is ignored).
    #[must_use]
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let trimmed = text.trim().trim_start_matches(['v', 'V']);
        let core = trimmed.split(['-', '+']).next()?;
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        parts.next().is_none().then_some(Self {
            major,
            minor,
            patch,
        })
    }

    /// The version of this build.
    #[must_use]
    pub(crate) fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Self {
            major: 0,
            minor: 0,
            patch: 0,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// A published release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Release {
    pub(crate) version: Version,
    /// The release page, for "What's new" and platforms without an installer.
    pub(crate) page_url: String,
    /// Release notes as written on GitHub (Markdown).
    pub(crate) notes: String,
    /// The Windows installer, when the release has one.
    pub(crate) installer: Option<Asset>,
}

/// A downloadable file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Asset {
    pub(crate) name: String,
    pub(crate) url: String,
    /// Size in bytes, as GitHub reports it.
    pub(crate) size: u64,
    /// Lower-case hex SHA-256, when GitHub reports a digest.
    pub(crate) sha256: Option<String>,
}

/// Why a check or download failed.
#[derive(Debug, Error)]
pub(crate) enum UpdateError {
    /// `curl` could not be started.
    #[error("could not start curl: {0}")]
    Launch(std::io::Error),
    /// The request failed (offline, GitHub unreachable, HTTP error).
    #[error("could not reach GitHub ({0})")]
    Network(String),
    /// GitHub answered with something unexpected.
    #[error("GitHub sent an unexpected reply: {0}")]
    Format(String),
    /// The file arrived, but not intact.
    #[error("the download was damaged ({0}); please try again")]
    Damaged(&'static str),
    /// Reading or writing the downloaded file failed.
    #[error("could not save the download: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

/// Reads GitHub's `releases/latest` reply.
///
/// # Errors
///
/// [`UpdateError::Format`] if the JSON or the tag's version is malformed.
pub(crate) fn parse_latest(json: &[u8]) -> Result<Release, UpdateError> {
    let api: ApiRelease =
        serde_json::from_slice(json).map_err(|error| UpdateError::Format(error.to_string()))?;
    let version = Version::parse(&api.tag_name)
        .ok_or_else(|| UpdateError::Format(format!("tag {:?} is not a version", api.tag_name)))?;
    let installer = api
        .assets
        .into_iter()
        .find(|asset| is_installer_name(&asset.name))
        .map(|asset| Asset {
            sha256: asset
                .digest
                .as_deref()
                .and_then(|digest| digest.strip_prefix("sha256:"))
                .map(str::to_ascii_lowercase),
            name: asset.name,
            url: asset.browser_download_url,
            size: asset.size,
        });
    Ok(Release {
        version,
        page_url: api.html_url,
        notes: api.body.unwrap_or_default(),
        installer,
    })
}

/// `Riffle-Setup-1.2.3.exe` and friends.
fn is_installer_name(name: &str) -> bool {
    name.to_ascii_lowercase().starts_with("riffle-setup")
        && Path::new(name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
}

/// Asks GitHub for the latest release. Blocking: call it off the UI thread.
///
/// # Errors
///
/// [`UpdateError`] when offline, rate-limited or sent malformed data.
pub(crate) fn fetch_latest() -> Result<Release, UpdateError> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases/latest");
    let output = curl()
        .args(["--max-time", "20"])
        .args(["--header", "Accept: application/vnd.github+json"])
        .arg(url)
        .output()
        .map_err(UpdateError::Launch)?;
    if !output.status.success() {
        return Err(UpdateError::Network(failure_text(&output.stderr)));
    }
    parse_latest(&output.stdout)
}

#[expect(
    clippy::disallowed_methods,
    reason = "runs on a background thread, polling the download's size"
)]
/// Downloads `asset` to `destination`, storing the bytes received so far in
/// `progress`, then checks its size and digest. Blocking.
///
/// # Errors
///
/// [`UpdateError`] if the transfer fails or the file is not intact.
pub(crate) fn download(
    asset: &Asset,
    destination: &Path,
    progress: &AtomicU64,
) -> Result<(), UpdateError> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut child = curl()
        .args(["--max-time", "1800", "--output"])
        .arg(destination)
        .arg(&asset.url)
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(UpdateError::Launch)?;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if let Ok(metadata) = std::fs::metadata(destination) {
            progress.store(metadata.len(), Ordering::Relaxed);
        }
        std::thread::sleep(Duration::from_millis(150));
    };
    if !status.success() {
        let mut stderr = Vec::new();
        if let Some(mut pipe) = child.stderr.take() {
            pipe.read_to_end(&mut stderr)?;
        }
        return Err(UpdateError::Network(failure_text(&stderr)));
    }
    let size = std::fs::metadata(destination)?.len();
    progress.store(size, Ordering::Relaxed);
    verify(destination, size, asset)
}

/// Checks a finished download against what GitHub says it should be.
fn verify(path: &Path, size: u64, asset: &Asset) -> Result<(), UpdateError> {
    if asset.size != 0 && size != asset.size {
        return Err(UpdateError::Damaged("wrong size"));
    }
    if let Some(expected) = &asset.sha256
        && sha256_hex(path)? != *expected
    {
        return Err(UpdateError::Damaged("checksum mismatch"));
    }
    Ok(())
}

/// The lower-case hex SHA-256 of a file.
fn sha256_hex(path: &Path) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        let Some(chunk) = buffer.get(..read).filter(|chunk| !chunk.is_empty()) else {
            break;
        };
        hasher.update(chunk);
    }
    Ok(hasher
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            for nibble in [byte >> 4, byte & 0x0f] {
                hex.push(char::from_digit(u32::from(nibble), 16).unwrap_or('0'));
            }
            hex
        }))
}

/// Where a downloaded installer is kept until it runs.
#[must_use]
pub(crate) fn download_path(asset: &Asset) -> PathBuf {
    let name = Path::new(&asset.name)
        .file_name()
        .map_or_else(|| "Riffle-Setup.exe".into(), ToOwned::to_owned);
    std::env::temp_dir().join("riffle-update").join(name)
}

/// The first line of curl's complaint, or a generic note.
fn failure_text(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map_or_else(|| "no details".to_owned(), ToOwned::to_owned)
}

/// A `curl` command with safe defaults: HTTPS only, follow redirects, fail
/// on HTTP errors, no progress meter, and no console window on Windows.
fn curl() -> Command {
    let mut command = Command::new(curl_program());
    command
        .args(["--fail", "--location", "--silent", "--show-error"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--user-agent", USER_AGENT]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        /// `CREATE_NO_WINDOW`: no console flashes up behind the app.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// The system curl: Windows' own copy in `System32` (never one from `PATH`),
/// or `curl` on other systems.
fn curl_program() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("SystemRoot").map_or_else(
            || PathBuf::from(r"C:\Windows\System32\curl.exe"),
            |root| PathBuf::from(root).join("System32").join("curl.exe"),
        )
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("curl")
    }
}

#[cfg(test)]
mod tests {
    use super::{Asset, UpdateError, Version, parse_latest, sha256_hex, verify};

    #[test]
    fn versions_parse_and_order() {
        let v = |text| Version::parse(text).unwrap();
        assert_eq!(v("v1.2.3").to_string(), "1.2.3");
        assert_eq!(v("0.10").to_string(), "0.10.0");
        assert_eq!(v("2.0.0-beta.1").to_string(), "2.0.0");
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("0.99.99"));
        assert!(Version::parse("one.two").is_none());
        assert!(Version::parse("1.2.3.4").is_none());
        assert!(Version::current() >= v("0.1.0"));
    }

    #[test]
    fn reads_githubs_reply() {
        let json = br#"{
            "tag_name": "v0.3.0",
            "html_url": "https://github.com/theclocker/riffle/releases/tag/v0.3.0",
            "body": "Faster thumbnails.",
            "assets": [
                {"name": "riffle-0.3.0-x86_64.zip", "browser_download_url": "https://x/zip", "size": 5},
                {"name": "Riffle-Setup-0.3.0.exe", "browser_download_url": "https://x/setup",
                 "size": 1234, "digest": "sha256:ABCDEF"}
            ]
        }"#;
        let release = parse_latest(json).unwrap();
        assert_eq!(release.version, Version::parse("0.3.0").unwrap());
        assert_eq!(release.notes, "Faster thumbnails.");
        let installer = release.installer.unwrap();
        assert_eq!(installer.url, "https://x/setup");
        assert_eq!(installer.size, 1234);
        assert_eq!(installer.sha256.as_deref(), Some("abcdef"));
    }

    #[test]
    fn tolerates_missing_fields_and_rejects_bad_tags() {
        let bare = br#"{"tag_name": "1.0.0", "html_url": "https://x"}"#;
        let release = parse_latest(bare).unwrap();
        assert!(release.installer.is_none());
        assert_eq!(release.notes, "");
        let bad = br#"{"tag_name": "nightly", "html_url": "https://x"}"#;
        assert!(matches!(parse_latest(bad), Err(UpdateError::Format(_))));
        assert!(matches!(
            parse_latest(b"<html>"),
            Err(UpdateError::Format(_))
        ));
    }

    #[test]
    fn downloads_are_verified() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("setup.exe");
        std::fs::write(&path, b"abc").unwrap();
        let digest = sha256_hex(&path).unwrap();
        assert_eq!(
            digest,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let asset = |size, sha256: Option<&str>| Asset {
            name: "Riffle-Setup.exe".into(),
            url: String::new(),
            size,
            sha256: sha256.map(ToOwned::to_owned),
        };
        assert!(verify(&path, 3, &asset(3, Some(&digest))).is_ok());
        assert!(verify(&path, 3, &asset(0, None)).is_ok());
        assert!(verify(&path, 3, &asset(4, None)).is_err());
        assert!(verify(&path, 3, &asset(3, Some("00"))).is_err());
    }
}
