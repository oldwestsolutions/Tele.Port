# Hardware Detection

## Purpose

Profile the Supplier's machine to determine what compute resources can be safely leased: GPU, CPU, storage, and bandwidth. Detection runs on first launch and can be re-triggered from the backend.

## Libraries and system calls

### CPU and memory

| OS | Library / API |
|----|----------------|
| All | [`sysinfo`](https://crates.io/crates/sysinfo) — `System::refresh_cpu_all()`, memory stats |

Reports: brand, logical/physical cores, utilization %, total/used RAM.

### GPU

| OS | Method | Crate / command |
|----|--------|-----------------|
| Windows, Linux | NVIDIA Management Library | `nvml-wrapper` |
| macOS | System profiler JSON | `system_profiler SPDisplaysDataType -json` |
| Fallback | Not detected | Returns `detected: false` |

**OPEN ITEM:** AMD/Intel GPU telemetry via ROCm, DirectX, or Metal APIs.

### Storage

| OS | Library |
|----|---------|
| All | `sysinfo::Disks` — excludes removable drives from lease candidates |

### Bandwidth

| OS | Method |
|----|--------|
| All | `sysinfo::Networks` counter delta over 500ms |

**OPEN ITEM:** Active speed test against Teleport endpoints for accurate upload capacity.

### Power / battery

| OS | Detection |
|----|-----------|
| Windows | PowerShell `Win32_Battery` |
| macOS | `pmset -g batt` |
| Linux | `/sys/class/power_supply/BAT0/status` and `capacity` |

When on battery, GPU and CPU leasing is **paused by default** unless the Supplier opts out via `allow_leasing_on_battery`.

## Safety reserves

The app never leases 100% of any resource, even if the Supplier sets max to 100%.

### Proposed defaults (OPEN ITEM — confirm with Teleport leadership)

| Resource | Default reserve | Constant |
|----------|-----------------|----------|
| CPU | 15% | `DEFAULT_CPU_RESERVE_PERCENT` |
| GPU | 15% | `DEFAULT_GPU_RESERVE_PERCENT` |
| RAM | 20% | `DEFAULT_RAM_RESERVE_PERCENT` |
| Storage | 10 GB | `DEFAULT_STORAGE_RESERVE_GB` |
| Bandwidth | 10% | `DEFAULT_BANDWIDTH_RESERVE_PERCENT` |

Implementation: `hardware/reserve.rs` → `apply_reserve()` caps supplier limits at `(100 - reserve)` and further reduces by current utilization headroom.

## Job tier qualification

After scan, the app assigns plain-language qualifications:

- **GPU Compute** — GPU detected, ≥ 4 GB VRAM
- **CPU Compute** — ≥ 4 cores, < 70% current load
- **Storage / Cache** — ≥ 50 GB free
- **Bandwidth / Network** — ≥ 10 Mbps upload estimate

Thresholds are heuristic placeholders; tune against real job catalog.

## Console demo

```bash
npm run hardware-demo
# or
cargo run --bin hardware-demo --manifest-path src-tauri/Cargo.toml
```

## Tests

Rust unit tests in `hardware/mod.rs` and `hardware/reserve.rs`. Run:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

## Module files

- `hardware/cpu.rs`
- `hardware/gpu.rs`
- `hardware/storage.rs`
- `hardware/bandwidth.rs`
- `hardware/power.rs`
- `hardware/reserve.rs`
- `hardware/types.rs`
