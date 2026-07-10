# Security and Sandboxing

## Threat model

A Supplier runs untrusted compute jobs dispatched by Teleport buyers. A malicious job must **not** be able to:

- Read files outside the leased workspace
- Access the Supplier's personal data, credentials, or wallet keys
- Escape to the host network except as explicitly allowed
- Exhaust 100% of CPU/GPU/RAM (reserve limits apply)

## Sandboxing approach

Work assignments include a `sandbox_profile` string. The app maps this to a `SandboxProfile` with:

- Network isolation (default: on for compute jobs)
- Read-only filesystem (default: on for compute jobs)
- Memory and CPU caps
- Explicit allowed mount list (e.g. `/tmp/teleport-work`)

### Current implementation

`security/executor.rs` validates limits and prepares an isolated workspace directory. Production execution is **simulated** until a container runtime is chosen.

### OPEN ITEM: Container runtime

Candidates (business/engineering decision):

- **Docker / Podman** — widely available; requires daemon on host
- **Firecracker microVM** — strong isolation; heavier ops burden
- **Windows Sandbox / WSL2** — platform-specific paths

Document the chosen runtime here before enabling real job execution.

## What the app CAN access

- Hardware telemetry (GPU/CPU/disk/network stats)
- Config in app data directory
- Wallet **public** address after user-initiated connection
- Sandboxed work directory only during job execution

## What the app CANNOT access

- Supplier wallet private keys (never stored)
- Arbitrary filesystem paths outside sandbox mounts
- Other users' data on multi-user systems (jobs run as restricted identity — TODO)

## Kill switch

`LeasingLimits.kill_switch_active` immediately zeros reported capacity and pauses the network client. UI exposes this on the dashboard.

## Battery protection

GPU/CPU leasing auto-pauses on battery unless `allow_leasing_on_battery` is enabled. Prevents thermal drain and unexpected resource use on laptops.

## Tauri surface

- CSP configured in `tauri.conf.json`
- IPC via explicit Tauri commands only — no arbitrary shell from UI
- Future: audit `capabilities/default.json` before production

## Files

- `src-tauri/src/security/profile.rs` — sandbox profiles
- `src-tauri/src/security/executor.rs` — validation and execution boundary
