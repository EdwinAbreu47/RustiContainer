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

/// Parsea una línea de comando respetando comillas simples y dobles.
pub fn split_command_shell(command: &str) -> Vec<String> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    shell_words::split(trimmed)
        .unwrap_or_else(|_| trimmed.split_whitespace().map(|s| s.to_string()).collect())
}

/// Extrae pares (host_port, container_port) desde `ports_json` (ej. `["18089:8089", "8080:80"]`).
pub fn parse_port_mappings(ports_json: &str) -> Vec<(u16, u16)> {
    let mut out = Vec::new();
    let Ok(items) = serde_json::from_str::<Vec<String>>(ports_json) else {
        return out;
    };
    for item in items {
        let clean = item.trim();
        if let Some((hp, cp)) = clean.split_once(':') {
            let cp_num = cp.split('/').next().unwrap_or(cp).trim().parse::<u16>();
            let hp_num = hp.trim().parse::<u16>();
            if let (Ok(h), Ok(c)) = (hp_num, cp_num) {
                if h > 0 && c > 0 {
                    out.push((h, c));
                }
            }
        }
    }
    out
}

/// Extrae `RUSTICONTAINER_WORKDIR` desde `env_json` si fue configurado.
pub fn resolve_working_dir(env_json: &str) -> Option<String> {
    serde_json::from_str::<std::collections::HashMap<String, String>>(env_json)
        .ok()
        .and_then(|m| m.get("RUSTICONTAINER_WORKDIR").cloned())
        .filter(|s| !s.trim().is_empty())
}
