#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crossbridge_core::{
    crypto::DeviceIdentity,
    discovery::DiscoveryService,
    transfer::TransferManager,
    storage::Storage,
};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, State};
use tokio::sync::Mutex;

struct AppState {
    discovery: Arc<Mutex<DiscoveryService>>,
    transfer_manager: Arc<Mutex<TransferManager>>,
    device_identity: Arc<Mutex<DeviceIdentity>>,
}

#[tauri::command]
async fn start_discovery(state: State<'_, AppState>) -> Result<(), String> {
    let discovery = state.discovery.lock().await;
    discovery.start().await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_discovered_devices(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let devices = state.discovery.lock().await.get_discovered().await;
    Ok(devices.into_iter().map(|d| d.device_name).collect())
}

#[tauri::command]
async fn send_file(
    state: State<'_, AppState>,
    file_path: String,
    device_id: String,
    device_address: String,
) -> Result<(), String> {
    let manager = state.transfer_manager.lock().await;
    let path = std::path::Path::new(&file_path);
    manager.send_file(path, &device_address).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_device_fingerprint(state: State<'_, AppState>) -> Result<String, String> {
    let identity = state.device_identity.lock().await;
    Ok(identity.fingerprint())
}

#[tauri::command]
async fn generate_qr_data(state: State<'_, AppState>) -> Result<String, String> {
    let identity = state.device_identity.lock().await;
    let fingerprint = identity.fingerprint();
    // Return a simple JSON with device info for QR encoding
    Ok(format!(r#"{{"fingerprint":"{}","name":"CrossBridge Desktop"}}"#, fingerprint))
}

fn main() {
    let device_identity = DeviceIdentity::generate();

    tauri::Builder::default()
        .manage(AppState {
            discovery: Arc::new(Mutex::new(DiscoveryService::new(
                "desktop-001".to_string(),
                53315,
                "CrossBridge Desktop".to_string(),
                "windows".to_string(),
                vec!["text".to_string(), "image".to_string(), "file".to_string()],
                device_identity.fingerprint(),
            ))),
            transfer_manager: Arc::new(Mutex::new(TransferManager::new())),
            device_identity: Arc::new(Mutex::new(device_identity)),
        })
        .invoke_handler(tauri::generate_handler![
            start_discovery,
            get_discovered_devices,
            send_file,
            get_device_fingerprint,
            generate_qr_data
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}