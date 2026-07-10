# Wallet Integration

## Purpose

Connect an **existing** Supplier wallet for payout display. The app does **not** generate, custody, or hold private keys on Teleport's behalf.

## Abstract interface

All chain-specific logic implements `WalletProvider`:

```rust
async fn connect(&mut self) -> Result<WalletConnectionState, WalletError>;
async fn disconnect(&mut self) -> Result<(), WalletError>;
async fn get_address(&self) -> Result<Option<String>, WalletError>;
async fn get_pending_balance(&self) -> Result<f64, WalletError>;
async fn get_payout_history(&self) -> Result<Vec<PayoutRecord>, WalletError>;
```

Core app code calls these generic functions. Swap implementations without changing UI or payout display logic.

## OPEN ITEM: Chain selection

**Not decided.** Options under consideration:

- Solana
- EVM-compatible chain(s)
- Multi-chain support

Do **not** assume a default chain in production. The current `PlaceholderWalletProvider` in `wallet/mock.rs` simulates connection for development.

## UI requirements (implemented)

- Connected wallet address (truncated)
- Pending balance from active leasing
- Historical payouts: timestamp, amount, resource type, status
- Clear copy when wallet is skipped: earnings accrue but are not claimable until connected

## Deferred wallet connection

Suppliers may complete onboarding and start leasing without a wallet. Payouts accrue server-side (settlement backend) and surface in the app once `connectWallet()` succeeds.

## Future implementation checklist

When chain is finalized:

1. Add chain SDK crate behind `WalletProvider` impl
2. Implement secure connection flow (browser extension, WalletConnect, or deep link — TBD)
3. Update `WALLET_INTEGRATION.md` with chain-specific address format and explorer links
4. Remove or gate `PlaceholderWalletProvider` to dev builds only

## Files

- `src-tauri/src/wallet/traits.rs` — trait definition
- `src-tauri/src/wallet/types.rs` — shared types
- `src-tauri/src/wallet/mock.rs` — placeholder provider
