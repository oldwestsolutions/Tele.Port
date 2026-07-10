use uuid::Uuid;

use super::types::{
    CapacityReport, NodeRegistration, WorkAssignment, WorkResult,
};

/// In-process mock of Teleport network layer for development.
pub struct MockNetworkServer {
    registered_devices: std::collections::HashMap<String, String>,
}

impl MockNetworkServer {
    pub fn new() -> Self {
        Self {
            registered_devices: std::collections::HashMap::new(),
        }
    }

    pub async fn register(
        &mut self,
        device_id: &str,
        _capacity: &CapacityReport,
    ) -> Result<NodeRegistration, String> {
        let token = format!("tok_{}", Uuid::new_v4());
        self.registered_devices
            .insert(device_id.to_string(), token.clone());

        Ok(NodeRegistration {
            device_id: device_id.to_string(),
            identity_token: token,
            registered_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub async fn report_capacity(
        &self,
        token: &str,
        _capacity: &CapacityReport,
    ) -> Result<(), String> {
        if !self.registered_devices.values().any(|t| t == token) {
            return Err("Invalid token".into());
        }
        Ok(())
    }

    pub async fn poll_work(&self, token: &str) -> Result<Option<WorkAssignment>, String> {
        if !self.registered_devices.values().any(|t| t == token) {
            return Err("Invalid token".into());
        }
        Ok(None)
    }

    pub async fn submit_result(&self, token: &str, _result: &WorkResult) -> Result<(), String> {
        if !self.registered_devices.values().any(|t| t == token) {
            return Err("Invalid token".into());
        }
        Ok(())
    }
}

impl Default for MockNetworkServer {
    fn default() -> Self {
        Self::new()
    }
}
