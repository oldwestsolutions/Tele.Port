use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletConnectionState {
    pub connected: bool,
    pub address: Option<String>,
    pub chain: String,
    pub pending_balance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayoutRecord {
    pub id: String,
    pub amount: f64,
    pub currency: String,
    pub resource_type: String,
    pub timestamp: String,
    pub status: PayoutStatus,
    pub tx_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayoutStatus {
    Pending,
    Completed,
    Failed,
}

#[derive(Debug, Error, Serialize)]
pub enum WalletError {
    #[error("Wallet not connected")]
    NotConnected,
    #[error("Connection cancelled by user")]
    Cancelled,
    #[error("Chain not configured: {0}")]
    ChainNotConfigured(String),
    #[error("Provider error: {0}")]
    Provider(String),
}
