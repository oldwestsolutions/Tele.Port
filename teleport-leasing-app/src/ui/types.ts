export interface CpuInfo {
  brand: string;
  logical_cores: number;
  physical_cores: number;
  utilization_percent: number;
  total_memory_gb: number;
  used_memory_gb: number;
  memory_utilization_percent: number;
}

export interface GpuInfo {
  detected: boolean;
  model: string | null;
  vram_gb: number | null;
  utilization_percent: number | null;
  driver_version: string | null;
  detection_method: string;
}

export interface StorageInfo {
  total_gb: number;
  available_gb: number;
  used_gb: number;
  mount_points: Array<{
    name: string;
    mount_point: string;
    available_gb: number;
    total_gb: number;
    is_removable: boolean;
  }>;
}

export interface BandwidthInfo {
  download_mbps: number;
  upload_mbps: number;
  measurement_method: string;
  interfaces: Array<{
    name: string;
    received_mb: number;
    transmitted_mb: number;
  }>;
}

export interface PowerState {
  on_battery: boolean;
  battery_percent: number | null;
  gpu_leasing_allowed: boolean;
  cpu_leasing_allowed: boolean;
}

export interface JobTierQualification {
  tier: string;
  qualified: boolean;
  reason: string;
}

export interface HardwareProfile {
  cpu: CpuInfo;
  gpu: GpuInfo;
  storage: StorageInfo;
  bandwidth: BandwidthInfo;
  power: PowerState;
  qualifications: JobTierQualification[];
  scanned_at: string;
}

export interface LeasingLimits {
  max_gpu_percent: number;
  max_cpu_percent: number;
  max_storage_gb: number;
  max_bandwidth_mbps: number;
  gpu_enabled: boolean;
  cpu_enabled: boolean;
  storage_enabled: boolean;
  bandwidth_enabled: boolean;
  allow_leasing_on_battery: boolean;
  availability_start_hour: number | null;
  availability_end_hour: number | null;
  kill_switch_active: boolean;
}

export interface ResourceAvailability {
  gpu_percent: number;
  cpu_percent: number;
  storage_gb: number;
  bandwidth_mbps: number;
  gpu_leasing_allowed: boolean;
  cpu_leasing_allowed: boolean;
}

export interface WalletConnectionState {
  connected: boolean;
  address: string | null;
  chain: string;
  pending_balance: number;
}

export interface PayoutRecord {
  id: string;
  amount: number;
  currency: string;
  resource_type: string;
  timestamp: string;
  status: "pending" | "completed" | "failed";
  tx_hash: string | null;
}

export type NodeStatus =
  | "offline"
  | "registering"
  | "active"
  | "paused"
  | "error";

export interface DashboardStatus {
  availability: ResourceAvailability;
  limits: LeasingLimits;
  node_status: NodeStatus;
  estimated_earnings_per_hour: number;
  device_id: string;
}

export interface NodeRegistration {
  device_id: string;
  identity_token: string;
  registered_at: string;
}
