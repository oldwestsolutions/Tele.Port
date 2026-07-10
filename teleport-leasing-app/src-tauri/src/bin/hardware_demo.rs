use teleport_leasing_app_lib::hardware::scan_hardware;

fn main() {
    println!("=== Teleport Leasing App — Hardware Detection Demo ===\n");

    let profile = scan_hardware();

    println!("CPU");
    println!("  Brand:              {}", profile.cpu.brand);
    println!("  Logical cores:      {}", profile.cpu.logical_cores);
    println!("  Physical cores:     {}", profile.cpu.physical_cores);
    println!("  Utilization:        {:.1}%", profile.cpu.utilization_percent);
    println!(
        "  Memory:             {:.1} / {:.1} GB ({:.0}% used)",
        profile.cpu.used_memory_gb,
        profile.cpu.total_memory_gb,
        profile.cpu.memory_utilization_percent
    );

    println!("\nGPU");
    if profile.gpu.detected {
        println!("  Model:              {}", profile.gpu.model.as_deref().unwrap_or("Unknown"));
        if let Some(vram) = profile.gpu.vram_gb {
            println!("  VRAM:               {:.1} GB", vram);
        }
        if let Some(util) = profile.gpu.utilization_percent {
            println!("  Utilization:        {:.1}%", util);
        }
        println!("  Detection method:   {}", profile.gpu.detection_method);
    } else {
        println!("  No GPU detected");
    }

    println!("\nStorage");
    println!("  Total:              {:.1} GB", profile.storage.total_gb);
    println!("  Available:          {:.1} GB", profile.storage.available_gb);
    println!("  Used:               {:.1} GB", profile.storage.used_gb);
    for mount in &profile.storage.mount_points {
        println!(
            "  Mount {}: {:.1} / {:.1} GB free",
            mount.mount_point, mount.available_gb, mount.total_gb
        );
    }

    println!("\nBandwidth");
    println!("  Download:           {:.2} Mbps", profile.bandwidth.download_mbps);
    println!("  Upload:             {:.2} Mbps", profile.bandwidth.upload_mbps);
    println!("  Method:             {}", profile.bandwidth.measurement_method);

    println!("\nPower");
    println!("  On battery:         {}", profile.power.on_battery);
    if let Some(pct) = profile.power.battery_percent {
        println!("  Battery level:      {:.0}%", pct);
    }
    println!(
        "  GPU leasing allowed: {}",
        profile.power.gpu_leasing_allowed
    );
    println!(
        "  CPU leasing allowed: {}",
        profile.power.cpu_leasing_allowed
    );

    println!("\nJob Tier Qualifications");
    for tier in &profile.qualifications {
        let status = if tier.qualified { "QUALIFIED" } else { "NOT QUALIFIED" };
        println!("  [{}] {} — {}", status, tier.tier, tier.reason);
    }

    println!("\nScanned at: {}", profile.scanned_at);
}
