import { useOnboarding } from "../hooks/useOnboarding";
import HardwareSummary from "../components/HardwareSummary";
import LimitsForm from "../components/LimitsForm";

interface Props {
  onComplete: () => void;
}

const STEPS = [
  "Scanning your device",
  "Review capabilities",
  "Set your limits",
  "Connect payout wallet",
  "Go live",
];

export default function Onboarding({ onComplete }: Props) {
  const {
    step,
    profile,
    limits,
    setLimits,
    walletConnected,
    walletSkipped,
    loading,
    error,
    saveLimits,
    connectWallet,
    skipWallet,
    finish,
    setStep,
  } = useOnboarding(onComplete);

  return (
    <div className="onboarding">
      <header className="onboarding-header">
        <div className="logo">Teleport</div>
        <p className="tagline">Leasing Node Setup</p>
      </header>

      <nav className="step-indicator">
        {STEPS.map((label, i) => (
          <div
            key={label}
            className={`step ${i === step ? "active" : ""} ${i < step ? "done" : ""}`}
          >
            <span className="step-num">{i + 1}</span>
            <span className="step-label">{label}</span>
          </div>
        ))}
      </nav>

      <main className="onboarding-content">
        {error && <div className="alert alert-error">{error}</div>}

        {step === 0 && (
          <div className="step-panel centered">
            <div className="spinner" />
            <h2>Scanning your hardware…</h2>
            <p className="muted">
              We're checking your GPU, CPU, storage, and network so we can show
              you what jobs your device qualifies for. Nothing is being leased
              yet.
            </p>
          </div>
        )}

        {step === 1 && profile && (
          <div className="step-panel">
            <h2>Here's what we found</h2>
            <p className="muted">
              This is a read-only snapshot of your device. No resources are
              shared until you confirm limits in the next step.
            </p>
            <HardwareSummary profile={profile} />
            <div className="actions">
              <button className="btn primary" onClick={() => setStep(2)}>
                Continue — set limits
              </button>
            </div>
          </div>
        )}

        {step === 2 && (
          <div className="step-panel">
            <h2>Set your limits</h2>
            <p className="muted">
              Choose how much of each resource you're willing to share. The app
              always keeps a safety reserve so your device stays responsive.
            </p>
            <LimitsForm limits={limits} onChange={setLimits} />
            <div className="actions">
              <button className="btn secondary" onClick={() => setStep(1)}>
                Back
              </button>
              <button
                className="btn primary"
                onClick={saveLimits}
                disabled={loading}
              >
                {loading ? "Saving…" : "Continue — wallet setup"}
              </button>
            </div>
          </div>
        )}

        {step === 3 && (
          <div className="step-panel">
            <h2>Connect your payout wallet</h2>
            <p className="muted">
              Teleport never creates or holds wallets for you. Connect an
              existing wallet to receive payouts. You can skip this for now —
              earnings will accrue and become claimable once you connect.
            </p>

            <div className="wallet-card">
              {walletConnected ? (
                <div className="wallet-connected">
                  <span className="status-dot active" />
                  Wallet connected
                </div>
              ) : (
                <>
                  <p className="open-item">
                    OPEN ITEM: Chain selection (Solana, EVM, or multi-chain) is
                    not finalized. A placeholder wallet is used for now.
                  </p>
                  <button
                    className="btn primary"
                    onClick={connectWallet}
                    disabled={loading}
                  >
                    {loading ? "Connecting…" : "Connect wallet"}
                  </button>
                  <button className="btn link" onClick={skipWallet}>
                    Skip for now — I'll connect later
                  </button>
                </>
              )}
            </div>

            <div className="actions">
              <button className="btn secondary" onClick={() => setStep(2)}>
                Back
              </button>
              <button
                className="btn primary"
                onClick={() => setStep(4)}
                disabled={!walletConnected && !walletSkipped}
              >
                Continue — go live
              </button>
            </div>
          </div>
        )}

        {step === 4 && (
          <div className="step-panel centered">
            <h2>Ready to join the network</h2>
            <p className="muted">
              Your device will register as an active supply node. You'll see
              live utilization and earnings on the dashboard.
            </p>
            <button
              className="btn primary large"
              onClick={finish}
              disabled={loading}
            >
              {loading ? "Registering…" : "Start leasing"}
            </button>
          </div>
        )}
      </main>
    </div>
  );
}
