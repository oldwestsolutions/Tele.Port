use async_trait::async_trait;

use super::types::{PayoutRecord, WalletConnectionState, WalletError};

/// Abstract wallet interface. Chain-specific SDKs implement this trait.
/// OPEN ITEM: Chain selection (Solana, EVM, multi-chain) is a business decision.
#[async_trait]
pub trait WalletProvider: Send + Sync {
    fn chain_id(&self) -> &str;
    async fn connect(&mut self) -> Result<WalletConnectionState, WalletError>;
    async fn disconnect(&mut self) -> Result<(), WalletError>;
    async fn get_address(&self) -> Result<Option<String>, WalletError>;
    async fn get_pending_balance(&self) -> Result<f64, WalletError>;
    async fn get_payout_history(&self) -> Result<Vec<PayoutRecord>, WalletError>;
    fn is_connected(&self) -> bool;
}
