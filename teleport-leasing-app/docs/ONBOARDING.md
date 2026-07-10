# Onboarding Flow

First-run experience for new Suppliers. Designed to build trust before any resource is leased.

## Steps

### 1. Hardware scan (automatic)

- Runs on first launch
- Calls `hardware::scan_hardware()` via Tauri IPC
- **Nothing is leased** during this step
- UI shows spinner with plain-language explanation

### 2. Review capabilities

- Presents CPU, GPU, storage, and network in non-technical terms
- Shows **job tier qualifications** (e.g. "GPU Compute — qualified")
- Warns if device is on battery
- Supplier clicks **Continue — set limits**

### 3. Set limits

Supplier configures:

| Control | Description |
|---------|-------------|
| GPU / CPU / Storage / Bandwidth toggles | Enable each resource type independently |
| Max % or GB sliders | Upper bound supplier is willing to share |
| Battery opt-out | Allow GPU/CPU on battery (off by default) |
| *(future)* Time-of-day window | Restrict leasing to certain hours |

Hard reserves apply on top of supplier limits (see [HARDWARE_DETECTION.md](HARDWARE_DETECTION.md)).

### 4. Connect payout wallet (optional)

- Explains: Teleport never custodies wallets
- **Connect wallet** or **Skip for now**
- Skipped wallets: copy states earnings accrue but aren't claimable until connected
- OPEN ITEM banner for unresolved chain selection

### 5. Go live

- **Start leasing** calls `register_node`
- Sets `onboarding_complete` in config
- Opens dashboard with live status

## Persistence

Config saved to platform config dir:

- Windows: `%APPDATA%\teleport-leasing-app\config.json`
- macOS: `~/Library/Application Support/teleport-leasing-app/config.json`
- Linux: `~/.config/teleport-leasing-app/config.json`

## Re-running onboarding

Not exposed in UI yet. TODO: Settings → Reset onboarding for testing.

## UI files

- `src/ui/pages/Onboarding.tsx`
- `src/ui/components/HardwareSummary.tsx`
- `src/ui/components/LimitsForm.tsx`
- `src/ui/hooks/useOnboarding.ts`
