import { invoke } from "@tauri-apps/api/core";
import type {
  DashboardStatus,
  HardwareProfile,
  LeasingLimits,
  NodeRegistration,
  NodeStatus,
  PayoutRecord,
  ResourceAvailability,
  WalletConnectionState,
} from "../types";

export const api = {
  scanHardware: () => invoke<HardwareProfile>("scan_hardware_command"),
  getLeasingLimits: () => invoke<LeasingLimits>("get_leasing_limits"),
  setLeasingLimits: (limits: LeasingLimits) =>
    invoke<ResourceAvailability>("set_leasing_limits", { limits }),
  getResourceAvailability: () =>
    invoke<ResourceAvailability>("get_resource_availability"),
  completeOnboarding: () => invoke<void>("complete_onboarding"),
  isOnboardingComplete: () => invoke<boolean>("is_onboarding_complete"),
  connectWallet: () => invoke<WalletConnectionState>("connect_wallet"),
  disconnectWallet: () => invoke<void>("disconnect_wallet"),
  getWalletStatus: () => invoke<WalletConnectionState>("get_wallet_status"),
  getPayoutHistory: () => invoke<PayoutRecord[]>("get_payout_history"),
  registerNode: () => invoke<NodeRegistration>("register_node"),
  getNodeStatus: () => invoke<NodeStatus>("get_node_status"),
  setKillSwitch: (active: boolean) =>
    invoke<void>("set_kill_switch", { active }),
  getDashboardStatus: () => invoke<DashboardStatus>("get_dashboard_status"),
};
