import type { LeasingLimits } from "../types";

interface Props {
  limits: LeasingLimits;
  onChange: (limits: LeasingLimits) => void;
}

function ResourceToggle({
  label,
  description,
  enabled,
  maxValue,
  maxLabel,
  onToggle,
  onMaxChange,
}: {
  label: string;
  description: string;
  enabled: boolean;
  maxValue: number;
  maxLabel: string;
  onToggle: (v: boolean) => void;
  onMaxChange: (v: number) => void;
}) {
  return (
    <div className="resource-card">
      <div className="resource-header">
        <div>
          <h3>{label}</h3>
          <p className="muted">{description}</p>
        </div>
        <label className="toggle">
          <input
            type="checkbox"
            checked={enabled}
            onChange={(e) => onToggle(e.target.checked)}
          />
          <span className="toggle-slider" />
        </label>
      </div>
      {enabled && (
        <div className="slider-row">
          <label>{maxLabel}</label>
          <input
            type="range"
            min={5}
            max={100}
            value={maxValue}
            onChange={(e) => onMaxChange(Number(e.target.value))}
          />
          <span className="slider-value">{maxValue}%</span>
        </div>
      )}
    </div>
  );
}

export default function LimitsForm({ limits, onChange }: Props) {
  const update = (partial: Partial<LeasingLimits>) =>
    onChange({ ...limits, ...partial });

  return (
    <div className="limits-form">
      <ResourceToggle
        label="GPU Compute"
        description="Share graphics processing for rendering and AI workloads"
        enabled={limits.gpu_enabled}
        maxValue={limits.max_gpu_percent}
        maxLabel="Maximum GPU to lease"
        onToggle={(v) => update({ gpu_enabled: v })}
        onMaxChange={(v) => update({ max_gpu_percent: v })}
      />
      <ResourceToggle
        label="CPU Compute"
        description="Share processor cores for general compute jobs"
        enabled={limits.cpu_enabled}
        maxValue={limits.max_cpu_percent}
        maxLabel="Maximum CPU to lease"
        onToggle={(v) => update({ cpu_enabled: v })}
        onMaxChange={(v) => update({ max_cpu_percent: v })}
      />
      <ResourceToggle
        label="Storage / Cache"
        description="Allocate disk space for distributed storage"
        enabled={limits.storage_enabled}
        maxValue={Math.min(limits.max_storage_gb, 500)}
        maxLabel="Maximum storage (GB)"
        onToggle={(v) => update({ storage_enabled: v })}
        onMaxChange={(v) => update({ max_storage_gb: v })}
      />
      <ResourceToggle
        label="Bandwidth / Network"
        description="Contribute upload bandwidth to the network"
        enabled={limits.bandwidth_enabled}
        maxValue={Math.min(limits.max_bandwidth_mbps, 200)}
        maxLabel="Maximum bandwidth (Mbps)"
        onToggle={(v) => update({ bandwidth_enabled: v })}
        onMaxChange={(v) => update({ max_bandwidth_mbps: v })}
      />

      <div className="resource-card safety-card">
        <h3>Safety Controls</h3>
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={limits.allow_leasing_on_battery}
            onChange={(e) =>
              update({ allow_leasing_on_battery: e.target.checked })
            }
          />
          Allow GPU/CPU leasing while on battery (not recommended)
        </label>
        <p className="muted small">
          By default, GPU and CPU leasing pauses when your device is unplugged.
          A built-in reserve always keeps part of your resources free for your
          own use.
        </p>
      </div>
    </div>
  );
}
