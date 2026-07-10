use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub detected: bool,
    pub model: Option<String>,
    pub vram_gb: Option<f64>,
    pub utilization_percent: Option<f32>,
    pub driver_version: Option<String>,
    pub detection_method: String,
}

pub fn detect_gpu() -> GpuInfo {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        if let Some(info) = detect_nvml_gpu() {
            return info;
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(info) = detect_macos_gpu() {
            return info;
        }
    }

    GpuInfo {
        detected: false,
        model: None,
        vram_gb: None,
        utilization_percent: None,
        driver_version: None,
        detection_method: "none".into(),
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn detect_nvml_gpu() -> Option<GpuInfo> {
    use nvml_wrapper::Nvml;

    let nvml = Nvml::init().ok()?;
    let device = nvml.device_by_index(0).ok()?;
    let name = device.name().ok()?;
    let memory = device.memory_info().ok()?;
    let utilization = device.utilization_rates().ok();

    Some(GpuInfo {
        detected: true,
        model: Some(name),
        vram_gb: Some(memory.total as f64 / (1024.0 * 1024.0 * 1024.0)),
        utilization_percent: utilization.map(|u| u.gpu as f32),
        driver_version: nvml.sys_driver_version().ok(),
        detection_method: "nvml".into(),
    })
}

#[cfg(target_os = "macos")]
fn detect_macos_gpu() -> Option<GpuInfo> {
    use std::process::Command;

    let output = Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let displays = json.get("SPDisplaysDataType")?.as_array()?;
    let first = displays.first()?;
    let model = first
        .get("_name")
        .or_else(|| first.get("sppci_model"))
        .and_then(|v| v.as_str())
        .map(String::from);

    Some(GpuInfo {
        detected: model.is_some(),
        model,
        vram_gb: None,
        utilization_percent: None,
        driver_version: None,
        detection_method: "system_profiler".into(),
    })
}
