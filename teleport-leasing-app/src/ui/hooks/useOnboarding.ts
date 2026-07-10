import { useCallback, useEffect, useState } from "react";
import { api } from "../api/tauri";
import type { HardwareProfile, LeasingLimits } from "../types";

const DEFAULT_LIMITS: LeasingLimits = {
  max_gpu_percent: 50,
  max_cpu_percent: 50,
  max_storage_gb: 100,
  max_bandwidth_mbps: 50,
  gpu_enabled: true,
  cpu_enabled: true,
  storage_enabled: false,
  bandwidth_enabled: false,
  allow_leasing_on_battery: false,
  availability_start_hour: null,
  availability_end_hour: null,
  kill_switch_active: false,
};

export function useOnboarding(onComplete: () => void) {
  const [step, setStep] = useState(0);
  const [profile, setProfile] = useState<HardwareProfile | null>(null);
  const [limits, setLimits] = useState<LeasingLimits>(DEFAULT_LIMITS);
  const [walletConnected, setWalletConnected] = useState(false);
  const [walletSkipped, setWalletSkipped] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [registered, setRegistered] = useState(false);

  const scan = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await api.scanHardware();
      setProfile(result);
      setStep(1);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    scan();
  }, [scan]);

  const saveLimits = async () => {
    setLoading(true);
    setError(null);
    try {
      await api.setLeasingLimits(limits);
      setStep(3);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const connectWallet = async () => {
    setLoading(true);
    setError(null);
    try {
      await api.connectWallet();
      setWalletConnected(true);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const skipWallet = () => {
    setWalletSkipped(true);
  };

  const finish = async () => {
    setLoading(true);
    setError(null);
    try {
      await api.registerNode();
      setRegistered(true);
      await api.completeOnboarding();
      onComplete();
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  return {
    step,
    setStep,
    profile,
    limits,
    setLimits,
    walletConnected,
    walletSkipped,
    loading,
    error,
    registered,
    scan,
    saveLimits,
    connectWallet,
    skipWallet,
    finish,
  };
}
