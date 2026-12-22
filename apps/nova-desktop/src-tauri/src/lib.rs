mod transfer;

use serde::Serialize;
use tauri::{AppHandle, State};
use transfer::{ShareState, ShareSummary};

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
async fn receive_share(
    app: AppHandle,
    invite: String,
    destination: String,
) -> Result<ReceivedSummary, String> {
    transfer::receive_share(invite, destination, app)
        .await
        .map(|received| ReceivedSummary {
            file_name: received.file_name,
            bytes_written: received.bytes_written,
            save_path: received.save_path,
        })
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
        .manage(ShareState::default())
        .invoke_handler(tauri::generate_handler![
            start_share,
            stop_share,
            receive_share,
            default_download_directory
        ])
        .run(tauri::generate_context!())
        .expect("error while running NovaShare");
}
