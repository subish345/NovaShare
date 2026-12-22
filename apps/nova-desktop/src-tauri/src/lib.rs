mod transfer;

use serde::Serialize;
use tauri::{AppHandle, State};
use transfer::{DownloadState, DownloadSummary, ShareState, ShareSummary};

#[tauri::command]
async fn start_share(
    app: AppHandle,
    file_path: String,
    file_name: Option<String>,
    state: State<'_, ShareState>,
) -> Result<ShareSummary, String> {
    transfer::start_share(file_path, file_name, app, state.inner()).await
}

#[tauri::command]
async fn stop_share(state: State<'_, ShareState>) -> Result<(), String> {
    transfer::stop_share(state.inner())
}

#[tauri::command]
async fn download_share(
    app: AppHandle,
    invite: String,
    state: State<'_, DownloadState>,
) -> Result<DownloadSummary, String> {
    transfer::download_share(invite, app, state.inner()).await
}

#[tauri::command]
async fn save_received_file(
    app: AppHandle,
    download_id: String,
    destination: String,
    state: State<'_, DownloadState>,
) -> Result<ReceivedSummary, String> {
    transfer::save_received_file(download_id, destination, app, state.inner())
        .await
        .map(|received| ReceivedSummary {
            file_name: received.file_name,
            bytes_written: received.bytes_written,
            save_path: received.save_path,
        })
}

#[tauri::command]
async fn cancel_download(
    download_id: String,
    state: State<'_, DownloadState>,
) -> Result<(), String> {
    transfer::cancel_download(download_id, state.inner()).await
}

#[tauri::command]
fn default_download_directory() -> Result<String, String> {
    let path = dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join("Downloads")))
        .ok_or_else(|| {
            "Could not find a Downloads folder. Choose a folder before receiving.".to_owned()
        })?;
    Ok(path.to_string_lossy().into_owned())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReceivedSummary {
    file_name: String,
    bytes_written: u64,
    save_path: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            transfer::cleanup_stale_downloads(app.handle());
            Ok(())
        })
        .manage(ShareState::default())
        .manage(DownloadState::default())
        .invoke_handler(tauri::generate_handler![
            start_share,
            stop_share,
            download_share,
            save_received_file,
            cancel_download,
            default_download_directory
        ])
        .run(tauri::generate_context!())
        .expect("error while running NovaShare");
}
