use super::profile::{SandboxProfile, SandboxResourceLimits};

/// Executes work assignments inside an isolated boundary.
/// Current implementation validates profile constraints and simulates execution.
/// Production: spawn container/VM per assignment — see docs/SECURITY.md.
pub struct SandboxExecutor {
    work_dir: std::path::PathBuf,
}

impl SandboxExecutor {
    pub fn new(work_dir: impl Into<std::path::PathBuf>) -> Self {
        Self {
            work_dir: work_dir.into(),
        }
    }

    pub fn prepare_workspace(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.work_dir).map_err(|e| e.to_string())
    }

    pub fn validate_assignment(
        &self,
        profile: &SandboxProfile,
        limits: &SandboxResourceLimits,
    ) -> Result<(), String> {
        if limits.memory_mb > profile.max_memory_mb {
            return Err(format!(
                "Requested memory {} MB exceeds sandbox max {} MB",
                limits.memory_mb, profile.max_memory_mb
            ));
        }
        if limits.cpu_percent > profile.max_cpu_percent {
            return Err(format!(
                "Requested CPU {}% exceeds sandbox max {}%",
                limits.cpu_percent, profile.max_cpu_percent
            ));
        }
        Ok(())
    }

    pub async fn execute_simulated(
        &self,
        assignment_id: &str,
        profile: &SandboxProfile,
    ) -> Result<String, String> {
        self.prepare_workspace()?;
        Ok(format!(
            "sandbox://{}/{}",
            profile.name,
            assignment_id
        ))
    }

    pub fn cleanup(&self) -> Result<(), String> {
        if self.work_dir.exists() {
            std::fs::remove_dir_all(&self.work_dir).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_over_limit_memory() {
        let executor = SandboxExecutor::new(std::env::temp_dir().join("teleport-test-sandbox"));
        let profile = SandboxProfile::default_compute();
        let limits = SandboxResourceLimits {
            memory_mb: 8192,
            cpu_percent: 10.0,
            disk_mb: 100,
        };
        assert!(executor.validate_assignment(&profile, &limits).is_err());
    }
}
