use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerSpec {
    pub name: String,
    pub command: String,
    pub cpu_limit: f64,
    pub memory_limit_mb: i64,
    pub rootfs_path: Option<String>,
    pub layer_paths: Vec<String>,
    pub env_json: String,
    pub security_profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerRuntimeState {
    pub name: String,
    pub running: bool,
    pub pid: i64,
    pub cpu_percent: f64,
    pub memory_mb: f64,
    pub driver_mode: String,
}

pub trait ContainerDriver: Send + Sync {
    fn mode_name(&self) -> &'static str;
    fn start(&self, spec: &ContainerSpec) -> Result<ContainerRuntimeState, String>;
    fn stop(&self, name: &str) -> Result<(), String>;
    fn status(&self, name: &str) -> Result<ContainerRuntimeState, String>;
    fn read_logs(&self, name: &str, tail: usize) -> Result<Vec<String>, String>;
}
