use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

use reqwest::blocking::Client;

use crate::services::update::{
    download_verified, fetch_latest_release_version_from_api_url, find_windows_installer,
    is_newer_version, normalize_version_tag, remove_old_installers, ReleaseAsset,
};

fn spawn_one_shot_http_response(
    status_line: &str,
    body: &str,
    content_type: &str,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
    let address = listener
        .local_addr()
        .expect("listener should expose local address");
    let status_line = status_line.to_string();
    let body = body.to_string();
    let content_type = content_type.to_string();

    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("test request should connect");
        let mut buffer = [0_u8; 4096];
        let _ = stream.read(&mut buffer);

        let response = format!(
            "{status_line}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream
            .write_all(response.as_bytes())
            .expect("response should be written");
        let _ = stream.flush();
    });

    (format!("http://{address}/latest"), handle)
}

fn test_http_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .expect("test client should build")
}

#[test]
fn normalize_version_tag_trims_and_removes_v_prefix() {
    assert_eq!(normalize_version_tag(" v2.1.0 "), "2.1.0");
    assert_eq!(normalize_version_tag("V3.0.1"), "3.0.1");
    assert_eq!(normalize_version_tag("2.0.0"), "2.0.0");
}

#[test]
fn fetch_latest_release_version_from_api_url_returns_normalized_tag() {
    let (url, server_handle) = spawn_one_shot_http_response(
        "HTTP/1.1 200 OK",
        r#"{"tag_name":" v2.3.4 "}"#,
        "application/json",
    );

    let result = fetch_latest_release_version_from_api_url(&test_http_client(), &url)
        .expect("successful response should return parsed version");
    server_handle
        .join()
        .expect("test server thread should complete");

    assert_eq!(result, "2.3.4");
}

#[test]
fn fetch_latest_release_version_from_api_url_returns_http_error_status() {
    let (url, server_handle) =
        spawn_one_shot_http_response("HTTP/1.1 503 Service Unavailable", "{}", "application/json");

    let error = fetch_latest_release_version_from_api_url(&test_http_client(), &url)
        .expect_err("non-success status should fail");
    server_handle
        .join()
        .expect("test server thread should complete");

    assert!(error.to_string().contains("HTTP 503"));
}

#[test]
fn fetch_latest_release_version_from_api_url_returns_parse_error_for_invalid_payload() {
    let (url, server_handle) = spawn_one_shot_http_response(
        "HTTP/1.1 200 OK",
        r#"{"unexpected":"shape"}"#,
        "application/json",
    );

    let error = fetch_latest_release_version_from_api_url(&test_http_client(), &url)
        .expect_err("invalid response payload should fail");
    server_handle
        .join()
        .expect("test server thread should complete");

    assert!(error
        .to_string()
        .contains("Failed to parse latest release API"));
}

#[test]
fn fetch_latest_release_version_from_api_url_returns_error_for_empty_version_tag() {
    let (url, server_handle) = spawn_one_shot_http_response(
        "HTTP/1.1 200 OK",
        r#"{"tag_name":"   v   "}"#,
        "application/json",
    );

    let error = fetch_latest_release_version_from_api_url(&test_http_client(), &url)
        .expect_err("empty normalized tag should fail");
    server_handle
        .join()
        .expect("test server thread should complete");

    assert!(error.to_string().contains("empty tag"));
}

// SHA-256 of "installer"
const INSTALLER_DIGEST: &str =
    "sha256:9c0d294c05fc1d88d698034609bb81c0c69196327594e4c69d2915c80fd9850c";

fn asset(name: &str, url: &str, digest: Option<&str>) -> ReleaseAsset {
    ReleaseAsset {
        name: name.to_string(),
        size: 9,
        digest: digest.map(ToString::to_string),
        browser_download_url: url.to_string(),
    }
}

fn download_to_temp(digest: Option<&str>, body: &str) -> (Result<(), String>, bool, Vec<u8>) {
    let target = std::env::temp_dir().join(format!("xne-test-{}.exe", uuid::Uuid::new_v4()));
    let (url, server_handle) =
        spawn_one_shot_http_response("HTTP/1.1 200 OK", body, "application/octet-stream");
    let mut progress = Vec::new();
    let result = download_verified(
        &test_http_client(),
        &asset("setup.exe", &url, digest),
        &target,
        |percent| progress.push(percent),
    )
    .map_err(|error| error.to_string());
    if digest.is_some() {
        server_handle
            .join()
            .expect("test server thread should complete");
    }
    let exists = target.exists();
    let _ = std::fs::remove_file(&target);
    (result, exists, progress)
}

#[test]
fn is_newer_version_compares_numerically() {
    assert!(is_newer_version("2.10.0", "2.9.9"));
    assert!(is_newer_version("3.0", "2.9.9"));
    assert!(!is_newer_version("3.0", "3.0.0"));
    assert!(!is_newer_version("2.6.0", "3.0.0"));
    assert!(!is_newer_version("latest", "3.0.0"));
}

#[test]
fn find_windows_installer_accepts_only_release_downloads() {
    let name = "Xiaomi.Note.Exporter_3.1.0_x64-setup.exe";
    let valid =
        format!("https://github.com/nogiszd/xiaomi-note-exporter/releases/download/v3.1.0/{name}");
    let assets = [
        asset("Xiaomi.Note.Exporter_3.1.0_amd64.deb", &valid, None),
        asset(name, &valid, None),
    ];
    assert_eq!(find_windows_installer(&assets).unwrap().name, name);
    assert!(find_windows_installer(&assets[..1]).is_err());

    for url in [
        valid.replace("https", "http"),
        valid.replace("github.com", "github.com.example.com"),
        valid.replace("nogiszd", "someone"),
    ] {
        assert!(find_windows_installer(&[asset(name, &url, None)]).is_err());
    }
}

#[test]
fn download_verified_keeps_a_file_with_the_right_checksum() {
    let (result, exists, progress) = download_to_temp(Some(INSTALLER_DIGEST), "installer");
    assert_eq!(result, Ok(()));
    assert!(exists);
    assert_eq!(progress.last(), Some(&100));
}

#[test]
fn download_verified_removes_a_changed_file() {
    for body in ["instaLLer", "install", "installer and more"] {
        let (result, exists, _) = download_to_temp(Some(INSTALLER_DIGEST), body);
        assert!(result.unwrap_err().contains("damaged"));
        assert!(!exists);
    }
}

#[test]
fn download_verified_requires_a_checksum() {
    let (result, exists, _) = download_to_temp(None, "installer");
    assert!(result.unwrap_err().contains("no checksum"));
    assert!(!exists);
}

#[test]
fn remove_old_installers_only_removes_update_folders() {
    let temp = std::env::temp_dir().join(format!("xne-test-{}", uuid::Uuid::new_v4()));
    let installer = "xiaomi-note-exporter-setup.exe";
    let update = temp.join(format!("xiaomi-note-exporter-{}", uuid::Uuid::new_v4()));
    let with_other_file = temp.join(format!("xiaomi-note-exporter-{}", uuid::Uuid::new_v4()));
    let unrelated = temp.join("xiaomi-note-exporter-backup");
    for directory in [&update, &with_other_file, &unrelated] {
        std::fs::create_dir_all(directory).unwrap();
        std::fs::write(directory.join(installer), "x").unwrap();
    }
    std::fs::write(with_other_file.join("notes.md"), "x").unwrap();

    assert!(!remove_old_installers(&temp));

    assert!(!update.exists());
    assert!(with_other_file.join("notes.md").exists());
    assert!(unrelated.join(installer).exists());

    std::fs::remove_dir_all(&with_other_file).unwrap();
    assert!(remove_old_installers(&temp));
    std::fs::remove_dir_all(&temp).unwrap();
}

#[cfg(target_os = "windows")]
#[test]
fn remove_old_installers_retries_a_running_installer() {
    let temp = std::env::temp_dir().join(format!("xne-test-{}", uuid::Uuid::new_v4()));
    let update = temp.join(format!("xiaomi-note-exporter-{}", uuid::Uuid::new_v4()));
    let installer = update.join("xiaomi-note-exporter-setup.exe");
    std::fs::create_dir_all(&update).unwrap();
    // ping stands in for the installer
    std::fs::copy("C:/Windows/System32/PING.EXE", &installer).unwrap();
    let mut running = std::process::Command::new(&installer)
        .args(["-n", "30", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();

    let removed_while_running = remove_old_installers(&temp);
    running.kill().unwrap();
    running.wait().unwrap();
    let removed_after = (0..20).any(|_| {
        thread::sleep(Duration::from_millis(100));
        remove_old_installers(&temp)
    });

    assert!(!removed_while_running);
    assert!(removed_after);
    assert!(!update.exists());
    std::fs::remove_dir_all(&temp).unwrap();
}
