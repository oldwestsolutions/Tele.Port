use uuid::Uuid;

use super::mock_server::MockNetworkServer;
use super::types::{
    CapacityReport, NetworkError, NodeRegistration, NodeStatus, WorkAssignment, WorkResult,
};

/// Client for Teleport network layer integration.
/// OPEN ITEM: Replace mock endpoints with finalized Teleport backend API contract.
pub struct NetworkClient {
    base_url: String,
    device_id: String,
    identity_token: Option<String>,
    status: NodeStatus,
    mock: MockNetworkServer,
}

impl Default for NetworkClient {
    fn default() -> Self {
        Self::new("https://api.teleport.services/mock")
    }
}

impl NetworkClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            device_id: Uuid::new_v4().to_string(),
            identity_token: None,
            status: NodeStatus::Offline,
            mock: MockNetworkServer::new(),
        }
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn status(&self) -> &NodeStatus {
        &self.status
    }

    pub async fn register(&mut self, capacity: &CapacityReport) -> Result<NodeRegistration, NetworkError> {
        self.status = NodeStatus::Registering;
        let registration = self
            .mock
            .register(&self.device_id, capacity)
            .await
            .map_err(|e| NetworkError::RegistrationFailed(e))?;

        self.identity_token = Some(registration.identity_token.clone());
        self.status = NodeStatus::Active;
        Ok(registration)
    }

    pub async fn report_capacity(&self, capacity: &CapacityReport) -> Result<(), NetworkError> {
        let token = self
            .identity_token
            .as_ref()
            .ok_or(NetworkError::NotRegistered)?;
        self.mock
            .report_capacity(token, capacity)
            .await
            .map_err(|e| NetworkError::Api(e))
    }

    pub async fn poll_work(&self) -> Result<Option<WorkAssignment>, NetworkError> {
        let token = self
            .identity_token
            .as_ref()
            .ok_or(NetworkError::NotRegistered)?;
        self.mock
            .poll_work(token)
            .await
            .map_err(|e| NetworkError::Api(e))
    }

    pub async fn submit_result(&self, result: &WorkResult) -> Result<(), NetworkError> {
        let token = self
            .identity_token
            .as_ref()
            .ok_or(NetworkError::NotRegistered)?;
        self.mock
            .submit_result(token, result)
            .await
            .map_err(|e| NetworkError::Api(e))
    }

    pub fn pause(&mut self) {
        self.status = NodeStatus::Paused;
    }

    pub fn resume(&mut self) {
        if self.identity_token.is_some() {
            self.status = NodeStatus::Active;
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}
