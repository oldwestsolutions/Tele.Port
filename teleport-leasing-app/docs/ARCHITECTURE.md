# Architecture

## Overview

The Teleport Leasing Node Application is a desktop supply-side client. It detects local hardware, lets the Supplier configure leasing limits, registers with Teleport's network layer, executes dispatched work inside sandboxes, streams verifiable usage proofs, and displays payout status.

```
┌─────────────────────────────────────────────────────────────┐
│                    Supplier UI (React)                        │
│  Onboarding → Limits → Wallet → Dashboard                   │
└──────────────────────────┬──────────────────────────────────┘
                           │ Tauri IPC
┌──────────────────────────▼──────────────────────────────────┐
│                 Rust backend (src-tauri)                     │
│  ┌──────────┐ ┌─────────┐ ┌────────┐ ┌──────────┐         │
│  │ hardware │ │ network │ │ wallet │ │telemetry │         │
│  └──────────┘ └────┬────┘ └────────┘ └────┬─────┘         │
│                    │                        │                │
│              ┌─────▼────────────────────────▼─────┐         │
│              │         security (sandbox)          │         │
│              └─────────────────────────────────────┘         │
└──────────────────────────┬──────────────────────────────────┘
                           │
         ┌─────────────────┼─────────────────┐
         ▼                 ▼                 ▼
  Teleport Network   Settlement /       Local OS
  Layer (mock)       Payout Backend     (GPU/CPU/disk/net)
```

## Module mapping (spec → repo)

| Spec path | Repo path | Role |
|-----------|-----------|------|
| `src/main/` | `src-tauri/src/lib.rs` | App lifecycle, Tauri commands, state |
| `src/ui/` or `src/renderer/` | `src/ui/` | Supplier-facing React UI |
| `src/hardware/` | `src-tauri/src/hardware/` | Detection and reserve logic |
| `src/network/` | `src-tauri/src/network/` | Network registration and work dispatch |
| `src/wallet/` | `src-tauri/src/wallet/` | Wallet abstraction |
| `src/telemetry/` | `src-tauri/src/telemetry/` | Usage proofs |

## Data flow

### Registration

1. UI calls `scan_hardware_command` → `hardware::scan_hardware()`
2. Supplier sets limits → persisted to `~/.config/teleport-leasing-app/config.json` (platform-specific)
3. UI calls `register_node` → `NetworkClient::register()` with capacity report
4. Network returns `device_id` + `identity_token`

### Steady state

1. App periodically reports available capacity (TODO: background task)
2. Network polls/dispatches `WorkAssignment`
3. `SandboxExecutor` validates profile and runs job in isolation
4. `TelemetryReporter` submits `ResourceUsageProof` via `NetworkClient::submit_result`
5. Settlement backend calculates payout (out of scope for this app)
6. Wallet module displays pending/historical payouts

## Network layer contract (stub)

**OPEN ITEM:** Finalize against Teleport backend API. Current mock implements:

| Operation | Method | Notes |
|-----------|--------|-------|
| Register device | `register(capacity)` | Returns identity token |
| Report capacity | `report_capacity(token, capacity)` | Periodic heartbeat |
| Poll work | `poll_work(token)` | Returns optional assignment |
| Submit result | `submit_result(token, result)` | Includes usage proof JSON |

Authentication uses a device identity token issued at registration. Replace `network/mock_server.rs` with HTTP client calls to the real API when the contract is available.

## State management

`AppState` (Rust `Mutex`) holds:

- Latest `HardwareProfile`
- `LeasingLimits` and `ResourceReserveConfig`
- `PlaceholderWalletProvider`
- `NetworkClient`
- Onboarding completion flag

## Security boundary

All dispatched work must pass through `security::SandboxExecutor`. See [SECURITY.md](SECURITY.md). The network module must not execute job payloads directly on the host.

## Out of scope

- Buyer marketplace UI
- Job scheduler logic (Teleport backend)
- On-chain settlement execution (wallet connects; chain TBD)
