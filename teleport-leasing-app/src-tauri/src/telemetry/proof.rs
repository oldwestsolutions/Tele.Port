use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageMetrics {
    pub gpu_seconds: f64,
    pub cpu_seconds: f64,
    pub storage_gb_hours: f64,
    pub bandwidth_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsageProof {
    pub proof_id: String,
    pub device_id: String,
    pub assignment_id: String,
    pub resource_type: String,
    pub metrics: UsageMetrics,
    pub started_at: String,
    pub completed_at: String,
    pub signature: String,
}

impl ResourceUsageProof {
    pub fn new(
        device_id: &str,
        assignment_id: &str,
        resource_type: &str,
        metrics: UsageMetrics,
    ) -> Self {
        let started = chrono::Utc::now();
        Self {
            proof_id: Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            assignment_id: assignment_id.to_string(),
            resource_type: resource_type.to_string(),
            metrics,
            started_at: started.to_rfc3339(),
            completed_at: chrono::Utc::now().to_rfc3339(),
            signature: format!("proof_{}", Uuid::new_v4()),
        }
    }
}
