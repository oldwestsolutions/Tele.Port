use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::hardware::reserve::{LeasingLimits, ResourceReserveConfig};
use crate::hardware::types::{HardwareProfile, ResourceAvailability};
use crate::hardware::{compute_leasable_capacity, scan_hardware};
use crate::network::types::{CapacityReport, NodeRegistration, NodeStatus};
use crate::network::NetworkClient;
use crate::wallet::types::{PayoutRecord, WalletConnectionState};
use crate::wallet::{PlaceholderWalletProvider, WalletProvider};

pub mod hardware;
pub mod network;
pub mod security;
pub mod telemetry;
pub mod wallet;

#[derive(Default)]
pub struct AppState {
    pub hardware: Option<HardwareProfile>,
    pub limits: LeasingLimits,
    pub reserve: ResourceReserveConfig,
    pub onboarding_complete: bool,
    pub wallet: PlaceholderWalletProvider,
    pub network: NetworkClient,
    pub estimated_earnings_per_hour: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub limits: LeasingLimits,
    pub reserve: ResourceReserveConfig,
    pub onboarding_complete: bool,
}

fn config_path() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("teleport-leasing-app")
        .join("config.json")
}

fn load_config() -> AppConfig {
    let path = config_path();
    if path.exists() {
        if let Ok(data) = std::fs::read_to_string(&path) {
            if let Ok(config) = serde_json::from_str(&data) {
                return config;
            }
        }
    }
    AppConfig {
        limits: LeasingLimits::default(),
        reserve: ResourceReserveConfig::default(),
        onboarding_complete: false,
    }
}

fn save_config(state: &AppState) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let config = AppConfig {
        limits: state.limits.clone(),
        reserve: state.reserve.clone(),
        onboarding_complete: state.onboarding_complete,
    };
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_hardware_command(state: State<'_, Mutex<AppState>>) -> Result<HardwareProfile, String> {
    let profile = scan_hardware();
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.hardware = Some(profile.clone());
    Ok(profile)
}

#[tauri::command]
fn get_leasing_limits(state: State<'_, Mutex<AppState>>) -> Result<LeasingLimits, String> {
    state
        .lock()
        .map(|s| s.limits.clone())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_leasing_limits(
    limits: LeasingLimits,
    state: State<'_, Mutex<AppState>>,
) -> Result<ResourceAvailability, String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.limits = limits;
    save_config(&state)?;
    compute_availability(&state)
}

#[tauri::command]
fn get_resource_availability(
    state: State<'_, Mutex<AppState>>,
) -> Result<ResourceAvailability, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    compute_availability(&state)
}

fn compute_availability(state: &AppState) -> Result<ResourceAvailability, String> {
    let profile = state
        .hardware
        .as_ref()
        .ok_or("Hardware not scanned yet")?;
    let mut availability = compute_leasable_capacity(profile, &state.limits, &state.reserve);

    let (gpu_ok, cpu_ok) = crate::hardware::power::effective_leasing_allowed(
        &profile.power,
        state.limits.allow_leasing_on_battery,
    );
    if !gpu_ok {
        availability.gpu_leasing_allowed = false;
        availability.gpu_percent = 0.0;
    }
    if !cpu_ok {
        availability.cpu_leasing_allowed = false;
        availability.cpu_percent = 0.0;
    }
    if state.limits.kill_switch_active {
        availability.gpu_percent = 0.0;
        availability.cpu_percent = 0.0;
        availability.storage_gb = 0.0;
        availability.bandwidth_mbps = 0.0;
    }

    Ok(availability)
}

#[tauri::command]
fn complete_onboarding(state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.onboarding_complete = true;
    save_config(&state)
}

#[tauri::command]
fn is_onboarding_complete(state: State<'_, Mutex<AppState>>) -> Result<bool, String> {
    state
        .lock()
        .map(|s| s.onboarding_complete)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn connect_wallet(state: State<'_, Mutex<AppState>>) -> Result<WalletConnectionState, String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    tauri::async_runtime::block_on(state.wallet.connect()).map_err(|e| e.to_string())
}

#[tauri::command]
fn disconnect_wallet(state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    tauri::async_runtime::block_on(state.wallet.disconnect()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_wallet_status(state: State<'_, Mutex<AppState>>) -> Result<WalletConnectionState, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok(WalletConnectionState {
        connected: state.wallet.is_connected(),
        address: tauri::async_runtime::block_on(state.wallet.get_address())
            .map_err(|e| e.to_string())?,
        chain: state.wallet.chain_id().into(),
        pending_balance: tauri::async_runtime::block_on(state.wallet.get_pending_balance())
            .map_err(|e| e.to_string())?,
    })
}

#[tauri::command]
fn get_payout_history(state: State<'_, Mutex<AppState>>) -> Result<Vec<PayoutRecord>, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    tauri::async_runtime::block_on(state.wallet.get_payout_history()).map_err(|e| e.to_string())
}

#[tauri::command]
fn register_node(state: State<'_, Mutex<AppState>>) -> Result<NodeRegistration, String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    let availability = compute_availability(&state)?;
    let capacity = CapacityReport {
        gpu_percent: if state.limits.gpu_enabled {
            availability.gpu_percent
        } else {
            0.0
        },
        cpu_percent: if state.limits.cpu_enabled {
            availability.cpu_percent
        } else {
            0.0
        },
        storage_gb: if state.limits.storage_enabled {
            availability.storage_gb
        } else {
            0.0
        },
        bandwidth_mbps: if state.limits.bandwidth_enabled {
            availability.bandwidth_mbps
        } else {
            0.0
        },
        gpu_enabled: state.limits.gpu_enabled,
        cpu_enabled: state.limits.cpu_enabled,
        storage_enabled: state.limits.storage_enabled,
        bandwidth_enabled: state.limits.bandwidth_enabled,
    };
    tauri::async_runtime::block_on(state.network.register(&capacity)).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_node_status(state: State<'_, Mutex<AppState>>) -> Result<NodeStatus, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok(state.network.status().clone())
}

#[tauri::command]
fn set_kill_switch(active: bool, state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.limits.kill_switch_active = active;
    if active {
        state.network.pause();
    } else {
        state.network.resume();
    }
    save_config(&state)
}

#[tauri::command]
fn get_dashboard_status(state: State<'_, Mutex<AppState>>) -> Result<DashboardStatus, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    let availability = compute_availability(&state).unwrap_or(ResourceAvailability {
        gpu_percent: 0.0,
        cpu_percent: 0.0,
        storage_gb: 0.0,
        bandwidth_mbps: 0.0,
        gpu_leasing_allowed: false,
        cpu_leasing_allowed: false,
    });

    Ok(DashboardStatus {
        availability,
        limits: state.limits.clone(),
        node_status: state.network.status().clone(),
        estimated_earnings_per_hour: state.estimated_earnings_per_hour,
        device_id: state.network.device_id().to_string(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStatus {
    pub availability: ResourceAvailability,
    pub limits: LeasingLimits,
    pub node_status: NodeStatus,
    pub estimated_earnings_per_hour: f64,
    pub device_id: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = load_config();
    let app_state = AppState {
        limits: config.limits,
        reserve: config.reserve,
        onboarding_complete: config.onboarding_complete,
        network: NetworkClient::new("https://api.teleport.services/mock"),
        ..Default::default()
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(app_state))
        .invoke_handler(tauri::generate_handler![
            scan_hardware_command,
            get_leasing_limits,
            set_leasing_limits,
            get_resource_availability,
            complete_onboarding,
            is_onboarding_complete,
            connect_wallet,
            disconnect_wallet,
            get_wallet_status,
            get_payout_history,
            register_node,
            get_node_status,
            set_kill_switch,
            get_dashboard_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
