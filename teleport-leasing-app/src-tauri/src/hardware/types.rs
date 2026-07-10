use serde::{Deserialize, Serialize};

use super::{bandwidth, cpu, gpu, power, storage};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub cpu: cpu::CpuInfo,
    pub gpu: gpu::GpuInfo,
    pub storage: storage::StorageInfo,
    pub bandwidth: bandwidth::BandwidthInfo,
    pub power: power::PowerState,
    pub qualifications: Vec<JobTierQualification>,
    pub scanned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobTierQualification {
    pub tier: String,
    pub qualified: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceAvailability {
    pub gpu_percent: f32,
    pub cpu_percent: f32,
    pub storage_gb: f64,
    pub bandwidth_mbps: f64,
    pub gpu_leasing_allowed: bool,
    pub cpu_leasing_allowed: bool,
}
