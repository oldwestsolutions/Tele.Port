use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRegistration {
    pub device_id: String,
    pub identity_token: String,
    pub registered_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeStatus {
    Offline,
    Registering,
    Active,
    Paused,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapacityReport {
    pub gpu_percent: f32,
    pub cpu_percent: f32,
    pub storage_gb: f64,
    pub bandwidth_mbps: f64,
    pub gpu_enabled: bool,
    pub cpu_enabled: bool,
    pub storage_enabled: bool,
    pub bandwidth_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkAssignment {
    pub assignment_id: String,
    pub resource_type: String,
    pub payload: serde_json::Value,
    pub sandbox_profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkResult {
    pub assignment_id: String,
    pub success: bool,
    pub usage_proof: serde_json::Value,
    pub error: Option<String>,
}

#[derive(Debug, Error, Serialize)]
pub enum NetworkError {
    #[error("Not registered with network")]
    NotRegistered,
    #[error("Registration failed: {0}")]
    RegistrationFailed(String),
    #[error("API error: {0}")]
    Api(String),
    #[error("Network unavailable")]
    Unavailable,
}
