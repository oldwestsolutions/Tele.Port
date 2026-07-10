use crate::network::NetworkClient;
use crate::network::types::WorkResult;

use super::proof::ResourceUsageProof;

pub struct TelemetryReporter {
    device_id: String,
}

impl TelemetryReporter {
    pub fn new(device_id: impl Into<String>) -> Self {
        Self {
            device_id: device_id.into(),
        }
    }

    pub async fn submit_proof(
        &self,
        client: &NetworkClient,
        proof: &ResourceUsageProof,
    ) -> Result<(), String> {
        let result = WorkResult {
            assignment_id: proof.assignment_id.clone(),
            success: true,
            usage_proof: serde_json::to_value(proof).map_err(|e| e.to_string())?,
            error: None,
        };
        client
            .submit_result(&result)
            .await
            .map_err(|e| e.to_string())
    }
}
