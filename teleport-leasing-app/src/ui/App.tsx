import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import Onboarding from "./pages/Onboarding";
import Dashboard from "./pages/Dashboard";

function App() {
  const [onboardingComplete, setOnboardingComplete] = useState<boolean | null>(
    null,
  );

  useEffect(() => {
    invoke<boolean>("is_onboarding_complete")
      .then(setOnboardingComplete)
      .catch(() => setOnboardingComplete(false));
  }, []);

  if (onboardingComplete === null) {
    return (
      <div className="app-loading">
        <div className="spinner" />
        <p>Starting Teleport Leasing Node…</p>
      </div>
    );
  }

  if (!onboardingComplete) {
    return (
      <Onboarding
        onComplete={() => setOnboardingComplete(true)}
      />
    );
  }

  return <Dashboard />;
}

export default App;
