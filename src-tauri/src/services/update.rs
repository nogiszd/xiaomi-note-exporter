use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use url::Url;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

const LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/nogiszd/xiaomi-note-exporter/releases/latest";

const RELEASE_DOWNLOAD_PATH: &str = "/nogiszd/xiaomi-note-exporter/releases/download/";
const INSTALLER_SUFFIX: &str = "_x64-setup.exe";
const TEMP_DIR_PREFIX: &str = "xiaomi-note-exporter-";
const TEMP_INSTALLER_NAME: &str = "xiaomi-note-exporter-setup.exe";

#[derive(Debug, Deserialize)]
struct LatestReleaseApiResponse {
    tag_name: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    /// Calculated by GitHub on upload, for example `sha256:5a56...`.
    pub digest: Option<String>,
    pub browser_download_url: String,
}

pub(crate) fn normalize_version_tag(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(|c: char| c == 'v' || c == 'V')
        .to_string()
}

fn build_client(timeout: Duration) -> AppResult<Client> {
    Client::builder()
        .timeout(timeout)
        .user_agent("xiaomi-note-exporter")
        .build()
        .map_err(|e| AppError::Message(format!("Failed to initialize HTTP client: {e}")))
}

pub fn fetch_latest_release_version() -> AppResult<String> {
    fetch_latest_release_version_from_api_url(
        &build_client(Duration::from_secs(20))?,
        LATEST_RELEASE_API_URL,
    )
}

/// Downloads the installer of the latest release and checks it against the
/// checksum published by GitHub. Returns the path of the verified file.
pub fn download_latest_installer(
    current_version: &str,
    on_progress: impl FnMut(u8),
) -> AppResult<PathBuf> {
    let client = build_client(Duration::from_secs(600))?;
    let release = fetch_latest_release(&client, LATEST_RELEASE_API_URL)?;
    let version = normalize_version_tag(&release.tag_name);
    if !is_newer_version(&version, current_version) {
        return Err(AppError::Message(
            "You already have the latest version.".to_string(),
        ));
    }

    let asset = find_windows_installer(&release.assets)?;
    let directory = std::env::temp_dir().join(format!("{TEMP_DIR_PREFIX}{}", Uuid::new_v4()));
    fs::create_dir(&directory)?;
    let installer = directory.join(TEMP_INSTALLER_NAME);
    if let Err(error) = download_verified(&client, asset, &installer, on_progress) {
        let _ = fs::remove_dir_all(&directory);
        return Err(error);
    }
    Ok(installer)
}

/// Removes installers left in the temp folder by earlier updates. Retries for a
/// while, because the installer that opened the app may still be running.
pub fn remove_old_installers_in_background() {
    std::thread::spawn(|| {
        for _ in 0..10 {
            if remove_old_installers(&std::env::temp_dir()) {
                return;
            }
            std::thread::sleep(Duration::from_secs(3));
        }
    });
}

/// Returns false when something could not be removed yet. Only touches folders
/// named by `download_latest_installer`, and only the installer inside them.
pub(crate) fn remove_old_installers(temp_dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(temp_dir) else {
        return true;
    };

    let mut all_removed = true;
    for entry in entries.flatten() {
        let is_update_dir = entry
            .file_name()
            .to_str()
            .and_then(|name| name.strip_prefix(TEMP_DIR_PREFIX))
            .is_some_and(|id| Uuid::try_parse(id).is_ok())
            && entry.file_type().is_ok_and(|kind| kind.is_dir());
        if !is_update_dir {
            continue;
        }

        let _ = fs::remove_file(entry.path().join(TEMP_INSTALLER_NAME));
        // fails when the folder is not empty
        all_removed &= fs::remove_dir(entry.path()).is_ok();
    }
    all_removed
}

/// On Windows the file cannot be deleted while it is open, so another running
/// copy of the app does not clean up a download in progress.
fn create_locked_file(path: &Path) -> std::io::Result<File> {
    let mut options = File::options();
    options.write(true).create_new(true);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        options.share_mode(FILE_SHARE_READ);
    }
    options.open(path)
}

pub(crate) fn is_newer_version(candidate: &str, current: &str) -> bool {
    let parse = |version: &str| {
        let mut parts = version
            .split('.')
            .map(|part| part.parse::<u64>().ok())
            .collect::<Option<Vec<_>>>()?;
        parts.resize(parts.len().max(4), 0);
        Some(parts)
    };
    matches!((parse(candidate), parse(current)), (Some(a), Some(b)) if a > b)
}

pub(crate) fn find_windows_installer(assets: &[ReleaseAsset]) -> AppResult<&ReleaseAsset> {
    let asset = assets
        .iter()
        .find(|asset| asset.name.ends_with(INSTALLER_SUFFIX))
        .ok_or_else(|| {
            AppError::Message("The latest release has no Windows installer.".to_string())
        })?;

    let url = Url::parse(&asset.browser_download_url)?;
    if url.scheme() != "https"
        || url.host_str() != Some("github.com")
        || !url.path().starts_with(RELEASE_DOWNLOAD_PATH)
    {
        return Err(AppError::Message(
            "The installer has an unexpected download address.".to_string(),
        ));
    }
    Ok(asset)
}

pub(crate) fn download_verified(
    client: &Client,
    asset: &ReleaseAsset,
    target: &Path,
    mut on_progress: impl FnMut(u8),
) -> AppResult<()> {
    let expected = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .ok_or_else(|| AppError::Message("The installer has no checksum.".to_string()))?;

    let mut response = client
        .get(&asset.browser_download_url)
        .send()
        .and_then(|response| response.error_for_status())
        .map_err(|e| AppError::Message(format!("Failed to download the update: {e}")))?;

    let mut file = create_locked_file(target)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_percent = 0;
    loop {
        let read = response
            .read(&mut buffer)
            .map_err(|e| AppError::Message(format!("Failed to download the update: {e}")))?;
        if read == 0 {
            break;
        }
        downloaded += read as u64;
        if downloaded > asset.size {
            break;
        }
        file.write_all(&buffer[..read])?;
        hasher.update(&buffer[..read]);

        let percent = (downloaded * 100 / asset.size.max(1)) as u8;
        if percent != last_percent {
            last_percent = percent;
            on_progress(percent);
        }
    }
    file.sync_all()?;

    let actual = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if downloaded != asset.size || !actual.eq_ignore_ascii_case(expected) {
        drop(file);
        let _ = fs::remove_file(target);
        return Err(AppError::Message(
            "The downloaded update is damaged. Try again.".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn fetch_latest_release_version_from_api_url(
    client: &Client,
    api_url: &str,
) -> AppResult<String> {
    fetch_latest_release(client, api_url).map(|release| normalize_version_tag(&release.tag_name))
}

fn fetch_latest_release(client: &Client, api_url: &str) -> AppResult<LatestReleaseApiResponse> {
    let response = client
        .get(api_url)
        .send()
        .map_err(|e| AppError::Message(format!("Failed to fetch latest release API: {e}")))?;

    if !response.status().is_success() {
        return Err(AppError::Message(format!(
            "Failed to fetch latest release API: HTTP {}",
            response.status()
        )));
    }

    let payload = response
        .json::<LatestReleaseApiResponse>()
        .map_err(|e| AppError::Message(format!("Failed to parse latest release API: {e}")))?;

    if normalize_version_tag(&payload.tag_name).is_empty() {
        return Err(AppError::Message(
            "Latest release API returned an empty tag.".to_string(),
        ));
    }

    Ok(payload)
}
