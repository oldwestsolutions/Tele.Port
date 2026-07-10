use serde::{Deserialize, Serialize};

/// Defines isolation boundaries for dispatched work units.
/// OPEN ITEM: Finalize container runtime (Docker, Podman, Firecracker, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxProfile {
    pub name: String,
    pub network_isolated: bool,
    pub filesystem_read_only: bool,
    pub max_memory_mb: u64,
    pub max_cpu_percent: f32,
    pub allowed_mounts: Vec<String>,
}

impl SandboxProfile {
    pub fn default_compute() -> Self {
        Self {
            name: "compute-default".into(),
            network_isolated: true,
            filesystem_read_only: true,
            max_memory_mb: 4096,
            max_cpu_percent: 50.0,
            allowed_mounts: vec!["/tmp/teleport-work".into()],
        }
    }

    pub fn default_storage() -> Self {
        Self {
            name: "storage-default".into(),
            network_isolated: false,
            filesystem_read_only: false,
            max_memory_mb: 512,
            max_cpu_percent: 10.0,
            allowed_mounts: vec!["/tmp/teleport-storage".into()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxResourceLimits {
    pub memory_mb: u64,
    pub cpu_percent: f32,
    pub disk_mb: u64,
}
