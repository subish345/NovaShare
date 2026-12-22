use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use axum::{
    Router,
    body::Body,
    extract::State,
    http::{HeaderMap, Response, StatusCode, header},
    routing::get,
};
use axum_server::tls_rustls::RustlsConfig;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use futures_util::StreamExt;
use get_if_addrs::{IfAddr, get_if_addrs};
use rcgen::generate_simple_self_signed;
use reqwest::Certificate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions as ScopedOpenOptions};
use tokio::{
    fs::{self, File, OpenOptions},
    io::{AsyncReadExt, AsyncWriteExt},
    sync::oneshot,
    time::sleep,
};
use tokio_util::io::ReaderStream;
use uuid::Uuid;

const INVITE_PREFIX: &str = "NOVA1:";
const SHARE_LIFETIME: Duration = Duration::from_secs(15 * 60);
const MAX_INVITE_BYTES: usize = 32 * 1024;

#[derive(Default)]
pub struct ShareState {
    shutdown: Arc<Mutex<Option<oneshot::Sender<()>>>>,
}

#[derive(Default)]
pub struct DownloadState {
    pending: Mutex<HashMap<String, PendingDownload>>,
}

#[derive(Clone)]
struct PendingDownload {
    temporary_path: PathBuf,
    file_name: String,
    bytes_written: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareSummary {
    pub file_name: String,
    pub file_size: u64,
    pub invite: String,
}

pub struct ReceivedFile {
    pub file_name: String,
    pub bytes_written: u64,
    pub save_path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSummary {
    pub download_id: String,
    pub file_name: String,
    pub bytes_written: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShareInvite {
    version: u8,
    addresses: Vec<Ipv4Addr>,
    port: u16,
    token: String,
    certificate_der: String,
    file_name: String,
    file_size: u64,
    sha256: String,
}

struct SharedFile {
    app: AppHandle,
    path: String,
    token: String,
    used: AtomicBool,
}

pub async fn start_share(
    path: String,
    preferred_name: Option<String>,
    app: AppHandle,
    state: &ShareState,
) -> Result<ShareSummary, String> {
    {
        let guard = state
            .shutdown
            .lock()
            .map_err(|_| "Share state is unavailable".to_owned())?;
        if guard.is_some() {
            return Err(
                "A share is already active. Stop it before creating another invite.".to_owned(),
            );
        }
    }

    let source = open_scoped_file(&app, &path, false)
        .map_err(|error| format!("Could not read the selected file: {error}"))?;
    let metadata = source
        .metadata()
        .map_err(|error| format!("Could not inspect the selected file: {error}"))?;
    if !metadata.is_file() {
        return Err("Choose a regular file to share.".to_owned());
    }
    let file_size = metadata.len();
    let path_name = Path::new(&path)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| "The selected file has no usable name.".to_owned())?
        .to_owned();
    let file_name = preferred_name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(path_name);
    drop(source);
    let sha256 = hash_file(&app, &path).await?;
    let addresses = lan_ipv4_addresses()?;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
        .map_err(|error| format!("Could not open a local sharing port: {error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("Could not configure the sharing port: {error}"))?;
    let port = listener
        .local_addr()
        .map_err(|error| format!("Could not read the sharing port: {error}"))?
        .port();

    let certified = generate_simple_self_signed(vec!["localhost".to_owned()])
        .map_err(|error| format!("Could not create a temporary TLS certificate: {error}"))?;
    let certificate_der = certified.cert.der().to_vec();
    let certificate_for_client = URL_SAFE_NO_PAD.encode(&certificate_der);
    let tls = RustlsConfig::from_der(vec![certificate_der], certified.signing_key.serialize_der())
        .await
        .map_err(|error| format!("Could not configure encrypted sharing: {error}"))?;

    let mut token_bytes = [0_u8; 32];
    getrandom::fill(&mut token_bytes)
        .map_err(|error| format!("Could not create an invite token: {error}"))?;
    let token = URL_SAFE_NO_PAD.encode(token_bytes);
    let invite = ShareInvite {
        version: 1,
        addresses,
        port,
        token: token.clone(),
        certificate_der: certificate_for_client,
        file_name: file_name.clone(),
        file_size,
        sha256,
    };
    let invite = serde_json::to_vec(&invite)
        .map(|bytes| format!("{INVITE_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes)))
        .map_err(|error| format!("Could not prepare the share invite: {error}"))?;

    let shared_file = Arc::new(SharedFile {
        app,
        path,
        token,
        used: AtomicBool::new(false),
    });
    let app = Router::new()
        .route("/download", get(download_file))
        .with_state(shared_file);
    let server = axum_server::from_tcp_rustls(listener, tls)
        .map_err(|error| format!("Could not start the secure sharing listener: {error}"))?;
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    {
        let mut guard = state
            .shutdown
            .lock()
            .map_err(|_| "Share state is unavailable".to_owned())?;
        if guard.is_some() {
            return Err(
                "A share was started by another action. Stop it before continuing.".to_owned(),
            );
        }
        *guard = Some(shutdown_sender);
    }
    let shutdown_state = Arc::clone(&state.shutdown);
    tauri::async_runtime::spawn(async move {
        tokio::select! {
            _ = server.serve(app.into_make_service()) => {},
            _ = shutdown_receiver => {},
            _ = sleep(SHARE_LIFETIME) => {},
        }
        if let Ok(mut guard) = shutdown_state.lock() {
            guard.take();
        }
    });

    Ok(ShareSummary {
        file_name,
        file_size,
        invite,
    })
}

pub fn stop_share(state: &ShareState) -> Result<(), String> {
    let sender = state
        .shutdown
        .lock()
        .map_err(|_| "Share state is unavailable".to_owned())?
        .take();
    if let Some(sender) = sender {
        let _ = sender.send(());
    }
    Ok(())
}

async fn download_file(
    State(shared_file): State<Arc<SharedFile>>,
    headers: HeaderMap,
) -> Result<Response<Body>, StatusCode> {
    let provided_token = headers
        .get("x-nova-token")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if provided_token != shared_file.token {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if shared_file.used.swap(true, Ordering::AcqRel) {
        return Err(StatusCode::GONE);
    }
    let file = open_scoped_file(&shared_file.app, &shared_file.path, false)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let file = File::from_std(file);
    let file_size = file
        .metadata()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .len();
    let stream = ReaderStream::new(file);
    let mut response = Response::new(Body::from_stream(stream));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/octet-stream"
            .parse()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        file_size
            .to_string()
            .parse()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        "no-store"
            .parse()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        "nosniff"
            .parse()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    Ok(response)
}

pub async fn download_share(
    invite_text: String,
    app: AppHandle,
    state: &DownloadState,
) -> Result<DownloadSummary, String> {
    let invite = parse_invite(&invite_text)?;
    let certificate_der = URL_SAFE_NO_PAD
        .decode(&invite.certificate_der)
        .map_err(|_| "The invite contains an invalid certificate.".to_owned())?;
    let url = format!("https://localhost:{}/download", invite.port);
    let mut response = None;
    let mut last_error = "The sender could not be reached.".to_owned();
    for address in &invite.addresses {
        let client = reqwest::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(30 * 60))
            .add_root_certificate(
                Certificate::from_der(&certificate_der)
                    .map_err(|_| "The invite certificate could not be read.".to_owned())?,
            )
            .resolve(
                "localhost",
                SocketAddr::new(IpAddr::V4(*address), invite.port),
            )
            .build()
            .map_err(|error| format!("Could not prepare the secure connection: {error}"))?;
        match client
            .get(&url)
            .header("x-nova-token", &invite.token)
            .send()
            .await
        {
            Ok(reply) => {
                response = Some(reply);
                break;
            }
            Err(error) => {
                let detail = if error.is_timeout() {
                    "timed out".to_owned()
                } else if error.is_connect() {
                    "could not connect".to_owned()
                } else {
                    "failed".to_owned()
                };
                last_error = format!("Connection to {address} {detail}.");
            }
        }
    }
    let response = response.ok_or_else(|| {
        format!(
            "Could not reach the sender. Check that both devices are on the same local network and that the sender firewall allows NovaShare. {last_error}"
        )
    })?;
    if !response.status().is_success() {
        return Err(match response.status() {
            StatusCode::GONE => "This invite has already been used.".to_owned(),
            StatusCode::UNAUTHORIZED => "The sender rejected this invite token.".to_owned(),
            _ => format!("The sender returned status {}.", response.status()),
        });
    }
    if response
        .content_length()
        .is_some_and(|length| length != invite.file_size)
    {
        return Err(
            "The sender reported a different file size. The download was stopped.".to_owned(),
        );
    }

    let temp_dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| format!("Could not find NovaShare's temporary folder: {error}"))?;
    fs::create_dir_all(&temp_dir)
        .await
        .map_err(|error| format!("Could not open NovaShare's temporary folder: {error}"))?;
    let safe_name = safe_file_name(&invite.file_name);
    let temporary_path = temp_dir.join(format!("novashare-{}.partial", Uuid::new_v4()));
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary_path)
        .await
        .map_err(|error| format!("Could not create a temporary download file: {error}"))?;
    let mut stream = response.bytes_stream();
    let mut hasher = Sha256::new();
    let mut bytes_written = 0_u64;
    let write_result: Result<(), String> = async {
        while let Some(chunk) = stream.next().await {
            let chunk =
                chunk.map_err(|error| format!("Transfer stopped before completion: {error}"))?;
            bytes_written = bytes_written
                .checked_add(chunk.len() as u64)
                .ok_or_else(|| "The received file is too large.".to_owned())?;
            if bytes_written > invite.file_size {
                return Err("The sender sent more data than the invite declared.".to_owned());
            }
            hasher.update(&chunk);
            output
                .write_all(&chunk)
                .await
                .map_err(|error| format!("Could not write the downloaded file: {error}"))?;
        }
        output
            .flush()
            .await
            .map_err(|error| format!("Could not finish writing the downloaded file: {error}"))?;
        if bytes_written != invite.file_size {
            return Err(format!(
                "The transfer ended early (received {bytes_written} of {} bytes).",
                invite.file_size
            ));
        }
        let actual_hash = hex_digest(hasher.finalize().as_slice());
        if actual_hash != invite.sha256 {
            return Err(
                "The file integrity check failed. The partial file was removed.".to_owned(),
            );
        }
        Ok(())
    }
    .await;
    drop(output);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary_path).await;
        return Err(error);
    }

    let download_id = Uuid::new_v4().to_string();
    let pending = PendingDownload {
        temporary_path: temporary_path.clone(),
        file_name: safe_name.clone(),
        bytes_written,
    };
    let registered = {
        state
            .pending
            .lock()
            .map(|mut downloads| downloads.insert(download_id.clone(), pending))
            .is_ok()
    };
    if !registered {
        let _ = fs::remove_file(&temporary_path).await;
        return Err("NovaShare's download state is unavailable.".to_owned());
    }
    Ok(DownloadSummary {
        download_id,
        file_name: safe_name,
        bytes_written,
    })
}

pub async fn save_received_file(
    download_id: String,
    destination: String,
    app: AppHandle,
    state: &DownloadState,
) -> Result<ReceivedFile, String> {
    let pending = state
        .pending
        .lock()
        .map_err(|_| "NovaShare's download state is unavailable.".to_owned())?
        .get(&download_id)
        .cloned()
        .ok_or_else(|| {
            "This verified download is no longer available. Receive it again.".to_owned()
        })?;
    copy_to_selected_file(&app, &destination, &pending.temporary_path).await?;
    state
        .pending
        .lock()
        .map_err(|_| "NovaShare's download state is unavailable.".to_owned())?
        .remove(&download_id);
    let _ = fs::remove_file(&pending.temporary_path).await;
    Ok(ReceivedFile {
        file_name: pending.file_name,
        bytes_written: pending.bytes_written,
        save_path: destination,
    })
}

pub async fn cancel_download(download_id: String, state: &DownloadState) -> Result<(), String> {
    let pending = state
        .pending
        .lock()
        .map_err(|_| "NovaShare's download state is unavailable.".to_owned())?
        .remove(&download_id);
    if let Some(pending) = pending {
        let _ = fs::remove_file(pending.temporary_path).await;
    }
    Ok(())
}

pub fn cleanup_stale_downloads(app: &AppHandle) {
    let Ok(cache_dir) = app.path().app_cache_dir() else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("novashare-") && name.ends_with(".partial") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn parse_invite(text: &str) -> Result<ShareInvite, String> {
    if text.len() > MAX_INVITE_BYTES || !text.starts_with(INVITE_PREFIX) {
        return Err("This does not look like a NovaShare invite.".to_owned());
    }
    let encoded = &text[INVITE_PREFIX.len()..];
    let bytes = URL_SAFE_NO_PAD.decode(encoded).map_err(|_| {
        "The invite text is not valid. Copy it again from the sending device.".to_owned()
    })?;
    let invite: ShareInvite = serde_json::from_slice(&bytes).map_err(|_| {
        "The invite could not be read. Copy it again from the sending device.".to_owned()
    })?;
    if invite.version != 1 {
        return Err("This NovaShare invite version is not supported.".to_owned());
    }
    if invite.addresses.is_empty()
        || invite.addresses.len() > 8
        || invite.port == 0
        || invite.token.len() < 32
    {
        return Err("The invite is missing connection details.".to_owned());
    }
    if invite.file_name.len() > 1024 || invite.sha256.len() != 64 {
        return Err("The invite contains invalid file information.".to_owned());
    }
    Ok(invite)
}

fn lan_ipv4_addresses() -> Result<Vec<Ipv4Addr>, String> {
    let mut addresses: Vec<Ipv4Addr> = get_if_addrs()
        .map_err(|error| format!("Could not inspect network interfaces: {error}"))?
        .into_iter()
        .filter_map(|interface| match interface.addr {
            IfAddr::V4(info)
                if !info.ip.is_loopback()
                    && !info.ip.is_link_local()
                    && !info.ip.is_unspecified() =>
            {
                Some(info.ip)
            }
            _ => None,
        })
        .collect();
    addresses = prioritize_private_addresses(addresses);
    if addresses.is_empty() {
        return Err("No local IPv4 network address was found. Connect both devices to the same network and try again.".to_owned());
    }
    Ok(addresses)
}

fn prioritize_private_addresses(mut addresses: Vec<Ipv4Addr>) -> Vec<Ipv4Addr> {
    addresses.sort_unstable_by_key(|address| (!address.is_private(), u32::from(*address)));
    addresses.dedup();
    addresses
}

async fn hash_file(app: &AppHandle, path: &str) -> Result<String, String> {
    let file = open_scoped_file(app, path, false)
        .map_err(|error| format!("Could not read the selected file: {error}"))?;
    let mut file = File::from_std(file);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 128 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .await
            .map_err(|error| format!("Could not verify the selected file: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex_digest(hasher.finalize().as_slice()))
}

fn open_scoped_file(app: &AppHandle, path: &str, write: bool) -> std::io::Result<std::fs::File> {
    let mut options = ScopedOpenOptions::new();
    if write {
        options.read(false).write(true).create(true).truncate(true);
    } else {
        options.read(true);
    }
    let path = reqwest::Url::parse(path)
        .map(FilePath::from)
        .unwrap_or_else(|_| PathBuf::from(path).into());
    app.fs().open(path, options)
}

async fn copy_to_selected_file(
    app: &AppHandle,
    destination: &str,
    temporary_path: &Path,
) -> Result<(), String> {
    let output = open_scoped_file(app, destination, true)
        .map_err(|error| format!("Could not open the selected Android save location: {error}"))?;
    let mut output = File::from_std(output);
    let mut input = File::open(temporary_path)
        .await
        .map_err(|error| format!("Could not reopen the verified download: {error}"))?;
    tokio::io::copy(&mut input, &mut output)
        .await
        .map_err(|error| format!("Could not save the received file: {error}"))?;
    output
        .flush()
        .await
        .map_err(|error| format!("Could not finish saving the received file: {error}"))?;
    Ok(())
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[(byte >> 4) as usize]));
        output.push(char::from(HEX[(byte & 0x0f) as usize]));
    }
    output
}

fn safe_file_name(name: &str) -> String {
    let leaf = name.rsplit(['/', '\\']).next().unwrap_or(name).trim();
    let cleaned: String = leaf
        .chars()
        .map(|character| {
            if character.is_control() || matches!(character, '/' | '\\' | ':') {
                '_'
            } else {
                character
            }
        })
        .take(240)
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "received-file".to_owned()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::prioritize_private_addresses;
    use std::net::Ipv4Addr;

    #[test]
    fn private_lan_addresses_are_tried_before_overlay_addresses() {
        let addresses = prioritize_private_addresses(vec![
            Ipv4Addr::new(100, 124, 167, 60),
            Ipv4Addr::new(192, 168, 1, 39),
            Ipv4Addr::new(10, 0, 0, 12),
            Ipv4Addr::new(192, 168, 1, 39),
        ]);

        assert_eq!(
            addresses,
            vec![
                Ipv4Addr::new(10, 0, 0, 12),
                Ipv4Addr::new(192, 168, 1, 39),
                Ipv4Addr::new(100, 124, 167, 60),
            ]
        );
    }
}
