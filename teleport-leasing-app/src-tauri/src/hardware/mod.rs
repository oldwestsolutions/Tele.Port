pub mod bandwidth;
pub mod cpu;
pub mod gpu;
pub mod power;
pub mod reserve;
pub mod storage;
pub mod types;

use crate::hardware::types::{HardwareProfile, JobTierQualification, ResourceAvailability};
use reserve::{apply_reserve, LeasingLimits, ResourceReserveConfig};

pub fn scan_hardware() -> HardwareProfile {
    let cpu = cpu::detect_cpu();
    let gpu = gpu::detect_gpu();
    let storage = storage::detect_storage();
    let bandwidth = bandwidth::measure_bandwidth();
    let power = power::detect_power_state();

    let qualifications = qualify_for_job_tiers(&cpu, &gpu, &storage, &bandwidth);

    HardwareProfile {
        cpu,
        gpu,
        storage,
        bandwidth,
        power,
        qualifications,
        scanned_at: chrono::Utc::now().to_rfc3339(),
    }
}

pub fn compute_leasable_capacity(
    profile: &HardwareProfile,
    limits: &LeasingLimits,
    reserve: &ResourceReserveConfig,
) -> ResourceAvailability {
    let max_gpu = apply_reserve(
        profile.gpu.utilization_percent.unwrap_or(0.0),
        limits.max_gpu_percent,
        reserve.gpu_reserve_percent,
    );
    let max_cpu = apply_reserve(
        profile.cpu.utilization_percent,
        limits.max_cpu_percent,
        reserve.cpu_reserve_percent,
    );

    ResourceAvailability {
        gpu_percent: max_gpu,
        cpu_percent: max_cpu,
        storage_gb: apply_storage_reserve(
            profile.storage.available_gb,
            limits.max_storage_gb,
            reserve.storage_reserve_gb,
        ),
        bandwidth_mbps: apply_bandwidth_reserve(
            profile.bandwidth.upload_mbps,
            limits.max_bandwidth_mbps,
            reserve.bandwidth_reserve_percent,
        ),
        gpu_leasing_allowed: profile.power.gpu_leasing_allowed,
        cpu_leasing_allowed: profile.power.cpu_leasing_allowed,
    }
}

fn apply_storage_reserve(available_gb: f64, max_allowed_gb: f64, reserve_gb: f64) -> f64 {
    let after_reserve = (available_gb - reserve_gb).max(0.0);
    after_reserve.min(max_allowed_gb)
}

fn apply_bandwidth_reserve(
    measured_mbps: f64,
    max_allowed_mbps: f64,
    reserve_percent: f32,
) -> f64 {
    let after_reserve = measured_mbps * (1.0 - (reserve_percent as f64 / 100.0));
    after_reserve.min(max_allowed_mbps)
}

fn qualify_for_job_tiers(
    cpu: &cpu::CpuInfo,
    gpu: &gpu::GpuInfo,
    storage: &storage::StorageInfo,
    bandwidth: &bandwidth::BandwidthInfo,
) -> Vec<JobTierQualification> {
    let mut tiers = Vec::new();

    if gpu.detected && gpu.vram_gb.unwrap_or(0.0) >= 4.0 {
        tiers.push(JobTierQualification {
            tier: "GPU Compute".into(),
            qualified: true,
            reason: format!(
                "Your {} with {:.1} GB VRAM can handle GPU rendering and AI workloads.",
                gpu.model.as_deref().unwrap_or("GPU"),
                gpu.vram_gb.unwrap_or(0.0)
            ),
        });
    } else if gpu.detected {
        tiers.push(JobTierQualification {
            tier: "GPU Compute".into(),
            qualified: false,
            reason: "GPU detected but VRAM is below the 4 GB minimum for GPU jobs.".into(),
        });
    }

    if cpu.logical_cores >= 4 && cpu.utilization_percent < 70.0 {
        tiers.push(JobTierQualification {
            tier: "CPU Compute".into(),
            qualified: true,
            reason: format!(
                "{} cores available with {:.0}% current load — suitable for CPU workloads.",
                cpu.logical_cores, cpu.utilization_percent
            ),
        });
    }

    if storage.available_gb >= 50.0 {
        tiers.push(JobTierQualification {
            tier: "Storage / Cache".into(),
            qualified: true,
            reason: format!(
                "{:.0} GB free disk space — qualifies for storage and cache jobs.",
                storage.available_gb
            ),
        });
    }

    if bandwidth.upload_mbps >= 10.0 {
        tiers.push(JobTierQualification {
            tier: "Bandwidth / Network".into(),
            qualified: true,
            reason: format!(
                "{:.1} Mbps upload — suitable for bandwidth contribution.",
                bandwidth.upload_mbps
            ),
        });
    }

    tiers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_returns_valid_profile() {
        let profile = scan_hardware();
        assert!(profile.cpu.logical_cores > 0);
        assert!(!profile.scanned_at.is_empty());
    }
}
