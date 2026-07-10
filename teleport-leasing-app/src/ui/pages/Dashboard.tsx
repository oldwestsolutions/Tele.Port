import { useCallback, useEffect, useState } from "react";
import { api } from "../api/tauri";
import type { DashboardStatus, PayoutRecord, WalletConnectionState } from "../types";

export default function Dashboard() {
  const [status, setStatus] = useState<DashboardStatus | null>(null);
  const [wallet, setWallet] = useState<WalletConnectionState | null>(null);
  const [payouts, setPayouts] = useState<PayoutRecord[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const [dash, walletStatus, history] = await Promise.all([
        api.getDashboardStatus(),
        api.getWalletStatus(),
        api.getPayoutHistory(),
      ]);
      setStatus(dash);
      setWallet(walletStatus);
      setPayouts(history);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    refresh();
    const interval = setInterval(refresh, 5000);
    return () => clearInterval(interval);
  }, [refresh]);

  const toggleResource = async (
    key: "gpu_enabled" | "cpu_enabled" | "storage_enabled" | "bandwidth_enabled",
  ) => {
    if (!status) return;
    const limits = {
      ...status.limits,
      [key]: !status.limits[key],
    };
    await api.setLeasingLimits(limits);
    refresh();
  };

  const toggleKillSwitch = async () => {
    if (!status) return;
    await api.setKillSwitch(!status.limits.kill_switch_active);
    refresh();
  };

  if (!status) {
    return (
      <div className="app-loading">
        <div className="spinner" />
        <p>Loading dashboard…</p>
      </div>
    );
  }

  const { availability, limits, node_status } = status;

  return (
    <div className="dashboard">
      <header className="dashboard-header">
        <div>
          <div className="logo">Teleport</div>
          <span className="node-id">Node {status.device_id.slice(0, 8)}…</span>
        </div>
        <div className="header-status">
          <span className={`status-pill ${node_status}`}>{node_status}</span>
          <button
            className={`btn kill-switch ${limits.kill_switch_active ? "active" : ""}`}
            onClick={toggleKillSwitch}
          >
            {limits.kill_switch_active ? "Leasing paused" : "Kill switch"}
          </button>
        </div>
      </header>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="dashboard-grid">
        <section className="panel earnings-panel">
          <h2>Earnings</h2>
          <div className="earnings-value">
            ${status.estimated_earnings_per_hour.toFixed(4)}
            <span className="muted">/ hr estimated</span>
          </div>
          {wallet && (
            <div className="wallet-mini">
              {wallet.connected ? (
                <>
                  <span className="status-dot active" />
                  {wallet.address?.slice(0, 10)}…{wallet.address?.slice(-6)}
                  <span className="muted">
                    Pending: ${wallet.pending_balance.toFixed(4)}
                  </span>
                </>
              ) : (
                <>
                  <span className="status-dot" />
                  No wallet connected — payouts accruing but not claimable
                  <button className="btn link" onClick={() => api.connectWallet().then(refresh)}>
                    Connect wallet
                  </button>
                </>
              )}
            </div>
          )}
        </section>

        <section className="panel resources-panel">
          <h2>Resources being leased</h2>
          <div className="resource-rows">
            <ResourceRow
              label="GPU"
              enabled={limits.gpu_enabled}
              value={`${availability.gpu_percent.toFixed(0)}%`}
              allowed={availability.gpu_leasing_allowed}
              onToggle={() => toggleResource("gpu_enabled")}
            />
            <ResourceRow
              label="CPU"
              enabled={limits.cpu_enabled}
              value={`${availability.cpu_percent.toFixed(0)}%`}
              allowed={availability.cpu_leasing_allowed}
              onToggle={() => toggleResource("cpu_enabled")}
            />
            <ResourceRow
              label="Storage"
              enabled={limits.storage_enabled}
              value={`${availability.storage_gb.toFixed(0)} GB`}
              allowed
              onToggle={() => toggleResource("storage_enabled")}
            />
            <ResourceRow
              label="Bandwidth"
              enabled={limits.bandwidth_enabled}
              value={`${availability.bandwidth_mbps.toFixed(1)} Mbps`}
              allowed
              onToggle={() => toggleResource("bandwidth_enabled")}
            />
          </div>
        </section>

        <section className="panel payouts-panel">
          <h2>Payout history</h2>
          {payouts.length === 0 ? (
            <p className="muted">No payouts yet. Start leasing to earn.</p>
          ) : (
            <table className="payout-table">
              <thead>
                <tr>
                  <th>Date</th>
                  <th>Resource</th>
                  <th>Amount</th>
                  <th>Status</th>
                </tr>
              </thead>
              <tbody>
                {payouts.map((p) => (
                  <tr key={p.id}>
                    <td>{new Date(p.timestamp).toLocaleDateString()}</td>
                    <td>{p.resource_type}</td>
                    <td>
                      {p.amount.toFixed(4)} {p.currency}
                    </td>
                    <td>{p.status}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      </div>
    </div>
  );
}

function ResourceRow({
  label,
  enabled,
  value,
  allowed,
  onToggle,
}: {
  label: string;
  enabled: boolean;
  value: string;
  allowed: boolean;
  onToggle: () => void;
}) {
  return (
    <div className={`resource-row ${!allowed ? "paused" : ""}`}>
      <div>
        <strong>{label}</strong>
        {!allowed && <span className="paused-badge">Paused (battery)</span>}
      </div>
      <span className="resource-value">{enabled ? value : "Off"}</span>
      <label className="toggle small">
        <input type="checkbox" checked={enabled} onChange={onToggle} />
        <span className="toggle-slider" />
      </label>
    </div>
  );
}
