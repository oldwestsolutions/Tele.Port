import type { HardwareProfile } from "../types";

interface Props {
  profile: HardwareProfile;
}

export default function HardwareSummary({ profile }: Props) {
  const { cpu, gpu, storage, bandwidth, power, qualifications } = profile;

  return (
    <div className="hardware-summary">
      <section className="summary-grid">
        <div className="summary-card">
          <span className="summary-label">Processor</span>
          <strong>{cpu.brand}</strong>
          <span className="muted">
            {cpu.logical_cores} cores · {cpu.utilization_percent.toFixed(0)}% in
            use
          </span>
        </div>
        <div className="summary-card">
          <span className="summary-label">Graphics</span>
          <strong>{gpu.detected ? gpu.model : "Not detected"}</strong>
          <span className="muted">
            {gpu.vram_gb ? `${gpu.vram_gb.toFixed(1)} GB VRAM` : "—"}
          </span>
        </div>
        <div className="summary-card">
          <span className="summary-label">Storage</span>
          <strong>{storage.available_gb.toFixed(0)} GB free</strong>
          <span className="muted">
            of {storage.total_gb.toFixed(0)} GB total
          </span>
        </div>
        <div className="summary-card">
          <span className="summary-label">Network</span>
          <strong>{bandwidth.upload_mbps.toFixed(1)} Mbps up</strong>
          <span className="muted">
            {bandwidth.download_mbps.toFixed(1)} Mbps down
          </span>
        </div>
      </section>

      {power.on_battery && (
        <div className="alert alert-warning">
          Your device is on battery. GPU and CPU leasing will stay paused until
          you plug in (unless you opt out in the next step).
          {power.battery_percent != null &&
            ` Battery: ${power.battery_percent.toFixed(0)}%`}
        </div>
      )}

      <section className="qualifications">
        <h3>What your device qualifies for</h3>
        {qualifications.length === 0 ? (
          <p className="muted">
            Your device may have limited job types available. You can still
            configure resources in the next step.
          </p>
        ) : (
          <ul>
            {qualifications.map((q) => (
              <li key={q.tier} className={q.qualified ? "qualified" : "not-qualified"}>
                <span className="tier-badge">{q.qualified ? "✓" : "—"}</span>
                <div>
                  <strong>{q.tier}</strong>
                  <p className="muted">{q.reason}</p>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
