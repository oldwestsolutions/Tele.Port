use async_trait::async_trait;
use uuid::Uuid;

use super::traits::WalletProvider;
use super::types::{PayoutRecord, PayoutStatus, WalletConnectionState, WalletError};

/// Placeholder wallet provider for development until chain is finalized.
pub struct PlaceholderWalletProvider {
    connected: bool,
    address: Option<String>,
    pending_balance: f64,
    history: Vec<PayoutRecord>,
}

impl PlaceholderWalletProvider {
    pub fn new() -> Self {
        Self {
            connected: false,
            address: None,
            pending_balance: 0.0,
            history: Vec::new(),
        }
    }

    pub fn accrue_pending(&mut self, amount: f64, resource_type: &str) {
        self.pending_balance += amount;
        self.history.push(PayoutRecord {
            id: Uuid::new_v4().to_string(),
            amount,
            currency: "USDC (placeholder)".into(),
            resource_type: resource_type.into(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            status: PayoutStatus::Pending,
            tx_hash: None,
        });
    }
}

impl Default for PlaceholderWalletProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl WalletProvider for PlaceholderWalletProvider {
    fn chain_id(&self) -> &str {
        "placeholder/testnet"
    }

    async fn connect(&mut self) -> Result<WalletConnectionState, WalletError> {
        self.connected = true;
        self.address = Some(format!("0xPLACEHOLDER{}", &Uuid::new_v4().to_string()[..8]));
        Ok(WalletConnectionState {
            connected: true,
            address: self.address.clone(),
            chain: self.chain_id().into(),
            pending_balance: self.pending_balance,
        })
    }

    async fn disconnect(&mut self) -> Result<(), WalletError> {
        self.connected = false;
        self.address = None;
        Ok(())
    }

    async fn get_address(&self) -> Result<Option<String>, WalletError> {
        Ok(self.address.clone())
    }

    async fn get_pending_balance(&self) -> Result<f64, WalletError> {
        Ok(self.pending_balance)
    }

    async fn get_payout_history(&self) -> Result<Vec<PayoutRecord>, WalletError> {
        Ok(self.history.clone())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}
