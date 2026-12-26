use crate::driver::{ContainerDriver, ContainerRuntimeState, ContainerSpec};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use sysinfo::{Pid as SysPid, ProcessesToUpdate, System};

static SANDBOX_CHILDREN: Lazy<Mutex<HashMap<String, Child>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub struct ProcessSandboxDriver {
    data_dir: PathBuf,
}

impl ProcessSandboxDriver {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    fn build_shell_command(command: &str) -> Command {
        if cfg!(target_os = "windows") {
            let mut cmd = Command::new("cmd");
            cmd.arg("/C").arg(command);
            cmd
        } else {
            let mut cmd = Command::new("/bin/sh");
            cmd.arg("-c").arg(command);
            cmd
        }
    }
}

impl ContainerDriver for ProcessSandboxDriver {
    fn mode_name(&self) -> &'static str {
        "process-sandbox"
    }

    fn start(&self, spec: &ContainerSpec) -> Result<ContainerRuntimeState, String> {
        let sandbox_dir = self.data_dir.join("sandboxes").join(&spec.name);
        fs::create_dir_all(&sandbox_dir).map_err(|e| format!("create sandbox dir: {e}"))?;

        let log_path = sandbox_dir.join("output.log");
        let stdout_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| format!("open log: {e}"))?;
        let stderr_file = stdout_file
            .try_clone()
            .map_err(|e| format!("clone log fd: {e}"))?;

        let mut cmd = Self::build_shell_command(&spec.command);
        let work_dir = crate::driver::resolve_working_dir(&spec.env_json)
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| sandbox_dir.clone());

        cmd.current_dir(&work_dir)
            .stdout(Stdio::from(stdout_file))
            .stderr(Stdio::from(stderr_file))
            .env_clear();

        #[cfg(windows)]
        for keep in ["SYSTEMROOT", "COMSPEC", "WINDIR", "PATH"] {
            if let Ok(val) = std::env::var(keep) {
                cmd.env(keep, val);
            }
        }
        #[cfg(not(windows))]
        {
            cmd.env("PATH", "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin")
                .env("HOME", "/root")
                .env("TERM", "xterm");
        }

        if let Ok(env_map) = serde_json::from_str::<HashMap<String, String>>(&spec.env_json) {
            for (k, v) in env_map {
                if !k.starts_with("RUSTICONTAINER_") {
                    cmd.env(k, v);
                }
            }
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("spawn sandbox process: {e}"))?;
        let pid = child.id();

        let mut guard = SANDBOX_CHILDREN
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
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
            driver_mode: self.mode_name().to_string(),
        })
    }

    fn stop(&self, name: &str) -> Result<(), String> {
        let mut guard = SANDBOX_CHILDREN
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
        if let Some(mut child) = guard.remove(name) {
            let _ = child.kill();
            let _ = child.wait();
        }
        Ok(())
    }

    fn status(&self, name: &str) -> Result<ContainerRuntimeState, String> {
        let mut guard = SANDBOX_CHILDREN
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
        if let Some(child) = guard.get_mut(name) {
            match child.try_wait() {
                Ok(None) => {
                    let pid = child.id();
                    let mut sys = System::new();
                    sys.refresh_processes(ProcessesToUpdate::Some(&[SysPid::from_u32(pid)]), true);
                    let (cpu, mem) = sys
                        .process(SysPid::from_u32(pid))
                        .map(|p| (p.cpu_usage() as f64, p.memory() as f64 / (1024.0 * 1024.0)))
                        .unwrap_or((0.0, 0.0));
                    return Ok(ContainerRuntimeState {
                        name: name.to_string(),
                        running: true,
                        pid: pid as i64,
                        cpu_percent: cpu,
                        memory_mb: mem,
                        driver_mode: self.mode_name().to_string(),
                    });
                }
                _ => {
                    guard.remove(name);
                }
            }
        }
        Ok(ContainerRuntimeState {
            name: name.to_string(),
            running: false,
            pid: 0,
            cpu_percent: 0.0,
            memory_mb: 0.0,
            driver_mode: self.mode_name().to_string(),
        })
    }

    fn read_logs(&self, name: &str, tail: usize) -> Result<Vec<String>, String> {
        let log_path = self.data_dir.join("sandboxes").join(name).join("output.log");
        if !log_path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&log_path).map_err(|e| format!("read log: {e}"))?;
        let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
        let start = lines.len().saturating_sub(tail);
        Ok(lines[start..].to_vec())
    }
}
