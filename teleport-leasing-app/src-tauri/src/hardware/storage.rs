use serde::{Deserialize, Serialize};
use sysinfo::Disks;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageInfo {
    pub total_gb: f64,
    pub available_gb: f64,
    pub used_gb: f64,
    pub mount_points: Vec<DiskMount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskMount {
    pub name: String,
    pub mount_point: String,
    pub available_gb: f64,
    pub total_gb: f64,
    pub is_removable: bool,
}

pub fn detect_storage() -> StorageInfo {
    let disks = Disks::new_with_refreshed_list();

    let mut mount_points = Vec::new();
    let mut total_gb = 0.0;
    let mut available_gb = 0.0;

    for disk in disks.list() {
        if disk.is_removable() {
            continue;
        }

        let disk_total = bytes_to_gb(disk.total_space());
        let disk_available = bytes_to_gb(disk.available_space());

        mount_points.push(DiskMount {
            name: disk.name().to_string_lossy().into_owned(),
            mount_point: disk.mount_point().to_string_lossy().into_owned(),
            available_gb: disk_available,
            total_gb: disk_total,
            is_removable: false,
        });

        total_gb += disk_total;
        available_gb += disk_available;
    }

    StorageInfo {
        total_gb,
        available_gb,
        used_gb: (total_gb - available_gb).max(0.0),
        mount_points,
    }
}

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}
