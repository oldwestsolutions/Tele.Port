# Teleport Leasing Node Application

Supply-side desktop client for [Teleport.services](https://teleport.services). Suppliers install this app to lease a configurable slice of their GPU, CPU, storage, and bandwidth to the Teleport compute network and receive crypto payouts to a connected wallet.

## Why Tauri

This project uses **Tauri 2** (not Electron) because:

- Smaller install footprint and lower idle memory/CPU use — important for an app whose job is to *not* waste the resources it leases
- Native Rust backend for hardware detection, sandboxing, and network I/O close to the OS
- Cross-platform builds for Windows, macOS, and Linux from one codebase

## Repository layout

```
teleport-leasing-app/
├── README.md                 ← you are here
├── docs/                     ← architecture and module documentation
├── src/
│   └── ui/                   ← React supplier UI (onboarding + dashboard)
├── src-tauri/src/            ← Rust backend (maps to spec's main/ + modules)
│   ├── hardware/             ← GPU, CPU, storage, bandwidth detection
│   ├── network/              ← Teleport network layer client (mock for now)
│   ├── wallet/               ← Abstracted payout wallet interface
│   ├── telemetry/            ← Usage proof generation and submission
│   ├── security/             ← Sandboxing profiles and executor
│   └── bin/hardware_demo.rs  ← Console demo (no UI required)
├── scripts/                  ← OS packaging helpers
└── tests/                    ← Integration test notes and Rust unit tests
```

The white paper specifies `src/main/` and `src/hardware/` at the top level. In Tauri projects, Rust lives under `src-tauri/src/` by convention. Module names and responsibilities match the spec; see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the mapping.

## Prerequisites

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://rustup.rs/) 1.70+
- Platform build tools for Tauri: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

## Quick start

```bash
cd teleport-leasing-app
npm install
npm run tauri dev
```

### Hardware detection demo (no UI)

Runs a local scan and prints GPU, CPU, storage, and bandwidth to the console:

```bash
npm run hardware-demo
```

## Build installers

```bash
# All platforms (on each respective OS)
npm run tauri build

# Or use helper scripts
./scripts/build-linux.sh
./scripts/build-macos.sh
./scripts/build-windows.ps1
```

## First-run flow

1. **Hardware scan** — detects capabilities; nothing is leased
2. **Review** — plain-language summary and job tier qualifications
3. **Limits** — supplier sets max % per resource, battery policy, kill switch
4. **Wallet** — connect existing wallet (optional; payouts accrue until connected)
5. **Go live** — registers with Teleport network layer and opens dashboard

See [docs/ONBOARDING.md](docs/ONBOARDING.md) for full detail.

## Open items (business decisions)

These are intentionally **not** hard-coded assumptions:

| Item | Location |
|------|----------|
| Blockchain / chain for payouts | [docs/WALLET_INTEGRATION.md](docs/WALLET_INTEGRATION.md) |
| Default resource reserve percentages | [docs/HARDWARE_DETECTION.md](docs/HARDWARE_DETECTION.md) |
| Teleport network API contract | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| Container runtime for job sandboxing | [docs/SECURITY.md](docs/SECURITY.md) |

## What this app is NOT

This is a **supply-side** node client only. It does not include buyer features (browsing jobs, renting compute). Those belong in a separate demand-side client.

## Contributing

Read the docs in `docs/` before changing a module. Every module should have a corresponding doc explaining behavior and open items.
