use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerState {
    pub on_battery: bool,
    pub battery_percent: Option<f32>,
    pub gpu_leasing_allowed: bool,
    pub cpu_leasing_allowed: bool,
}

pub fn detect_power_state() -> PowerState {
    let on_battery = is_on_battery();
    PowerState {
        on_battery,
        battery_percent: read_battery_percent(),
        gpu_leasing_allowed: !on_battery,
        cpu_leasing_allowed: !on_battery,
    }
}

pub fn effective_leasing_allowed(
    power: &PowerState,
    allow_leasing_on_battery: bool,
) -> (bool, bool) {
    if allow_leasing_on_battery {
        (true, true)
    } else {
        (power.gpu_leasing_allowed, power.cpu_leasing_allowed)
    }
}

fn is_on_battery() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance -ClassName Win32_Battery -ErrorAction SilentlyContinue) -ne $null; if ($?) { (Get-CimInstance Win32_Battery).BatteryStatus -eq 1 }",
            ])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            return text.trim().eq_ignore_ascii_case("true") || text.contains("1");
        }
        false
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("pmset").args(["-g", "batt"]).output() {
            let text = String::from_utf8_lossy(&output.stdout);
            return text.contains("Battery Power") || text.contains("discharging");
        }
        false
    }

    #[cfg(target_os = "linux")]
    {
        use std::fs;
        if let Ok(status) = fs::read_to_string("/sys/class/power_supply/BAT0/status") {
            return status.trim().eq_ignore_ascii_case("Discharging");
        }
        false
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        false
    }
}

fn read_battery_percent() -> Option<f32> {
    #[cfg(target_os = "linux")]
    {
        use std::fs;
        let capacity = fs::read_to_string("/sys/class/power_supply/BAT0/capacity").ok()?;
        return capacity.trim().parse().ok();
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("pmset").args(["-g", "batt"]).output().ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for part in text.split_whitespace() {
            if part.ends_with('%') {
                return part.trim_end_matches('%').parse().ok();
            }
        }
    }

    None
}
