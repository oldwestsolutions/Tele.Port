use serde::{Deserialize, Serialize};
use sysinfo::{CpuRefreshKind, RefreshKind, System};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub brand: String,
    pub logical_cores: u32,
    pub physical_cores: u32,
    pub utilization_percent: f32,
    pub total_memory_gb: f64,
    pub used_memory_gb: f64,
    pub memory_utilization_percent: f32,
}

pub fn detect_cpu() -> CpuInfo {
    let mut system = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(sysinfo::MemoryRefreshKind::everything()),
    );
    system.refresh_cpu_all();
    system.refresh_memory();
    std::thread::sleep(std::time::Duration::from_millis(200));
    system.refresh_cpu_all();

    let logical_cores = system.cpus().len() as u32;
    let utilization_percent = if logical_cores > 0 {
        system.cpus().iter().map(|c| c.cpu_usage()).sum::<f32>() / logical_cores as f32
    } else {
        0.0
    };

    let total_memory_gb = bytes_to_gb(system.total_memory());
    let used_memory_gb = bytes_to_gb(system.used_memory());

    CpuInfo {
        brand: system
            .cpus()
            .first()
            .map(|c| c.brand().to_string())
            .unwrap_or_else(|| "Unknown CPU".into()),
        logical_cores,
        physical_cores: system.physical_core_count().unwrap_or(logical_cores as usize) as u32,
        utilization_percent,
        total_memory_gb,
        used_memory_gb,
        memory_utilization_percent: if total_memory_gb > 0.0 {
            (used_memory_gb / total_memory_gb * 100.0) as f32
        } else {
            0.0
        },
    }
}

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}
