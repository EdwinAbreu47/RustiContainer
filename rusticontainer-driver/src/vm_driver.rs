use crate::driver::{ContainerDriver, ContainerRuntimeState, ContainerSpec};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

static VM_CHILDREN: Lazy<Mutex<HashMap<String, Child>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// Traduce una ruta Windows (`E:\Sistemas\...`) a ruta WSL2 (`/mnt/e/Sistemas/...`).
pub fn windows_to_wsl_path(win_path: &str) -> String {
    let normalized = win_path.replace('\\', "/");
    if normalized.len() >= 2 && normalized.as_bytes()[1] == b':' {
        let drive = (normalized.as_bytes()[0] as char).to_ascii_lowercase();
        let rest = &normalized[2..];
        format!("/mnt/{drive}{rest}")
    } else {
        normalized
    }
}

pub struct VmContainerDriver {
    data_dir: PathBuf,
    backend: &'static str, // "wsl2" | "lima"
}

impl VmContainerDriver {
    pub fn wsl2(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            backend: "wsl2",
        }
    }

    pub fn lima(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            backend: "lima",
        }
    }

    fn build_vm_command(&self, spec: &ContainerSpec, sandbox_dir: &PathBuf) -> Command {
        let work_path = if self.backend == "wsl2" {
            windows_to_wsl_path(&sandbox_dir.to_string_lossy())
        } else {
            sandbox_dir.to_string_lossy().to_string()
        };

        let mut env_prefix = String::new();
        if let Ok(env_map) = serde_json::from_str::<HashMap<String, String>>(&spec.env_json) {
            for (k, v) in env_map {
                let escaped = v.replace('\'', "'\\''");
                env_prefix.push_str(&format!("export {k}='{escaped}'; "));
            }
        }

        let inner = format!("cd '{work_path}' && {env_prefix}{}", spec.command);

        if self.backend == "wsl2" {
            let mut cmd = Command::new("wsl.exe");
            cmd.args(["--", "sh", "-c", &inner]);
            cmd
        } else {
            let mut cmd = Command::new("limactl");
            cmd.args(["shell", "default", "sh", "-c", &inner]);
            cmd
        }
    }
}

impl ContainerDriver for VmContainerDriver {
    fn mode_name(&self) -> &'static str {
        self.backend
    }

    fn start(&self, spec: &ContainerSpec) -> Result<ContainerRuntimeState, String> {
        let sandbox_dir = self.data_dir.join("sandboxes").join(&spec.name);
        fs::create_dir_all(&sandbox_dir).map_err(|e| format!("create vm sandbox dir: {e}"))?;
        let log_path = sandbox_dir.join("output.log");
        let stdout_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| format!("open vm log: {e}"))?;
        let stderr_file = stdout_file
            .try_clone()
            .map_err(|e| format!("clone vm log fd: {e}"))?;

        let mut cmd = self.build_vm_command(spec, &sandbox_dir);
        cmd.stdout(Stdio::from(stdout_file))
            .stderr(Stdio::from(stderr_file));

        let child = cmd
            .spawn()
            .map_err(|e| format!("spawn {} container: {e}", self.backend))?;
        let pid = child.id();

        let mut guard = VM_CHILDREN
            .lock()
            .map_err(|_| "vm lock poisoned".to_string())?;
        if let Some(mut old) = guard.remove(&spec.name) {
            let _ = old.kill();
            let _ = old.wait();
        }
        guard.insert(spec.name.clone(), child);

        Ok(ContainerRuntimeState {
            name: spec.name.clone(),
            running: true,
            pid: pid as i64,
            cpu_percent: 0.0,
            memory_mb: 0.0,
            driver_mode: self.backend.to_string(),
        })
    }

    fn stop(&self, name: &str) -> Result<(), String> {
        let mut guard = VM_CHILDREN
            .lock()
            .map_err(|_| "vm lock poisoned".to_string())?;
        if let Some(mut child) = guard.remove(name) {
            let _ = child.kill();
            let _ = child.wait();
        }
        Ok(())
    }

    fn status(&self, name: &str) -> Result<ContainerRuntimeState, String> {
        let mut guard = VM_CHILDREN
            .lock()
            .map_err(|_| "vm lock poisoned".to_string())?;
        if let Some(child) = guard.get_mut(name) {
            if let Ok(None) = child.try_wait() {
                return Ok(ContainerRuntimeState {
                    name: name.to_string(),
                    running: true,
                    pid: child.id() as i64,
                    cpu_percent: 0.0,
                    memory_mb: 0.0,
                    driver_mode: self.backend.to_string(),
                });
            }
            guard.remove(name);
        }
        Ok(ContainerRuntimeState {
            name: name.to_string(),
            running: false,
            pid: 0,
            cpu_percent: 0.0,
            memory_mb: 0.0,
            driver_mode: self.backend.to_string(),
        })
    }

    fn read_logs(&self, name: &str, tail: usize) -> Result<Vec<String>, String> {
        let log_path = self.data_dir.join("sandboxes").join(name).join("output.log");
        if !log_path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&log_path).map_err(|e| format!("read vm log: {e}"))?;
        let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
        let start = lines.len().saturating_sub(tail);
        Ok(lines[start..].to_vec())
    }
}
