use serde::{Deserialize, Serialize};

/// Hard-coded minimum reserves so the host OS stays responsive.
/// OPEN ITEM: Teleport leadership should confirm these defaults before production.
pub const DEFAULT_CPU_RESERVE_PERCENT: f32 = 15.0;
pub const DEFAULT_GPU_RESERVE_PERCENT: f32 = 15.0;
pub const DEFAULT_RAM_RESERVE_PERCENT: f32 = 20.0;
pub const DEFAULT_STORAGE_RESERVE_GB: f64 = 10.0;
pub const DEFAULT_BANDWIDTH_RESERVE_PERCENT: f32 = 10.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceReserveConfig {
    pub cpu_reserve_percent: f32,
    pub gpu_reserve_percent: f32,
    pub ram_reserve_percent: f32,
    pub storage_reserve_gb: f64,
    pub bandwidth_reserve_percent: f32,
}

impl Default for ResourceReserveConfig {
    fn default() -> Self {
        Self {
            cpu_reserve_percent: DEFAULT_CPU_RESERVE_PERCENT,
            gpu_reserve_percent: DEFAULT_GPU_RESERVE_PERCENT,
            ram_reserve_percent: DEFAULT_RAM_RESERVE_PERCENT,
            storage_reserve_gb: DEFAULT_STORAGE_RESERVE_GB,
            bandwidth_reserve_percent: DEFAULT_BANDWIDTH_RESERVE_PERCENT,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeasingLimits {
    pub max_gpu_percent: f32,
    pub max_cpu_percent: f32,
    pub max_storage_gb: f64,
    pub max_bandwidth_mbps: f64,
    pub gpu_enabled: bool,
    pub cpu_enabled: bool,
    pub storage_enabled: bool,
    pub bandwidth_enabled: bool,
    pub allow_leasing_on_battery: bool,
    pub availability_start_hour: Option<u8>,
    pub availability_end_hour: Option<u8>,
    pub kill_switch_active: bool,
}

impl Default for LeasingLimits {
    fn default() -> Self {
        Self {
            max_gpu_percent: 50.0,
            max_cpu_percent: 50.0,
            max_storage_gb: 100.0,
            max_bandwidth_mbps: 50.0,
            gpu_enabled: true,
            cpu_enabled: true,
            storage_enabled: false,
            bandwidth_enabled: false,
            allow_leasing_on_battery: false,
            availability_start_hour: None,
            availability_end_hour: None,
            kill_switch_active: false,
        }
    }
}

/// Applies supplier limit and hard reserve. Never returns more than (100 - reserve).
pub fn apply_reserve(current_utilization: f32, supplier_max_percent: f32, reserve_percent: f32) -> f32 {
    let ceiling = (100.0 - reserve_percent).max(0.0);
    let supplier_cap = supplier_max_percent.min(ceiling);
    let headroom = (100.0 - current_utilization).max(0.0);
    supplier_cap.min(headroom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_never_exceeds_ceiling() {
        assert_eq!(apply_reserve(0.0, 100.0, 15.0), 85.0);
        assert_eq!(apply_reserve(0.0, 50.0, 15.0), 50.0);
        assert_eq!(apply_reserve(80.0, 50.0, 15.0), 20.0);
    }
}
