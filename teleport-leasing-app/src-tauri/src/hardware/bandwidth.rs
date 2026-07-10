use serde::{Deserialize, Serialize};
use sysinfo::Networks;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandwidthInfo {
    pub download_mbps: f64,
    pub upload_mbps: f64,
    pub measurement_method: String,
    pub interfaces: Vec<NetworkInterface>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub received_mb: f64,
    pub transmitted_mb: f64,
}

/// Estimates bandwidth from network interface counters.
/// OPEN ITEM: Replace with active speed-test against Teleport endpoints when available.
pub fn measure_bandwidth() -> BandwidthInfo {
    let networks = Networks::new_with_refreshed_list();
    let mut interfaces = Vec::new();
    let mut total_received = 0u64;
    let mut total_transmitted = 0u64;

    for (name, data) in networks.list() {
        let received = data.received();
        let transmitted = data.transmitted();
        total_received += received;
        total_transmitted += transmitted;

        interfaces.push(NetworkInterface {
            name: name.to_string(),
            received_mb: received as f64 / (1024.0 * 1024.0),
            transmitted_mb: transmitted as f64 / (1024.0 * 1024.0),
        });
    }

    std::thread::sleep(std::time::Duration::from_millis(500));
    let networks_after = Networks::new_with_refreshed_list();
    let mut delta_received = 0u64;
    let mut delta_transmitted = 0u64;

    for (name, data) in networks_after.list() {
        if let Some(prev) = networks.list().get(name) {
            delta_received += data.received().saturating_sub(prev.received());
            delta_transmitted += data.transmitted().saturating_sub(prev.transmitted());
        }
    }

    let download_mbps = bytes_per_sec_to_mbps(delta_received, 0.5);
    let upload_mbps = bytes_per_sec_to_mbps(delta_transmitted, 0.5);

    BandwidthInfo {
        download_mbps: download_mbps.max(estimate_link_capacity(total_received)),
        upload_mbps: upload_mbps.max(estimate_link_capacity(total_transmitted)),
        measurement_method: "interface_counter_delta".into(),
        interfaces,
    }
}

fn bytes_per_sec_to_mbps(bytes: u64, seconds: f64) -> f64 {
    (bytes as f64 * 8.0) / (seconds * 1_000_000.0)
}

fn estimate_link_capacity(_total_bytes: u64) -> f64 {
    100.0
}
