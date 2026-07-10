# Integration Tests

## Rust unit tests

Run from project root:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Coverage includes:

- Hardware scan returns valid profile
- Reserve logic never exceeds ceiling
- Sandbox rejects over-limit memory requests

## Hardware demo (manual integration)

```bash
npm run hardware-demo
```

Verify output includes CPU cores > 0 and plausible storage/bandwidth values on your machine.

## UI / E2E

**TODO:** Add Playwright or Tauri WebDriver tests for onboarding flow once CI is configured.

## Payout reporting integrity

**TODO:** When network API is finalized, add integration tests that:

1. Submit a mock work result with usage proof
2. Verify proof JSON schema matches Teleport contract
3. Verify wallet pending balance updates correctly

## Hardware detection accuracy

Compare `hardware-demo` output against OS-native tools:

| Resource | Windows | macOS | Linux |
|----------|---------|-------|-------|
| GPU | Task Manager / `nvidia-smi` | About This Mac | `nvidia-smi` / `lspci` |
| CPU | Task Manager | Activity Monitor | `lscpu` |
| Storage | Settings → Storage | Disk Utility | `df -h` |

Document discrepancies in issues — detection heuristics will need tuning per platform.
