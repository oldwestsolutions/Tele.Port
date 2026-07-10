# Telemetry

## Purpose

Generate and submit verifiable proof of resource contribution to Teleport for payout calculation.

## Components

- `telemetry/proof.rs` — `ResourceUsageProof` struct with metrics and signature placeholder
- `telemetry/reporter.rs` — submits proofs via `NetworkClient::submit_result`

## Usage proof fields

| Field | Description |
|-------|-------------|
| `proof_id` | Unique proof identifier |
| `device_id` | Registered node ID |
| `assignment_id` | Work unit reference |
| `resource_type` | gpu, cpu, storage, bandwidth |
| `metrics` | GPU-seconds, CPU-seconds, storage GB-hours, bandwidth GB |
| `signature` | Cryptographic attestation (placeholder) |

**OPEN ITEM:** Replace placeholder signature with Teleport-specified attestation (TPM, SGX, or signed report from sandbox).

## Integration

After sandboxed job completion:

1. Build `ResourceUsageProof`
2. `TelemetryReporter::submit_proof()` → network layer
3. Settlement backend calculates payout (external)

## Future work

- Background reporter task aligned with network heartbeat interval
- Local proof buffer for offline retry
- Correlation with wallet pending balance updates
