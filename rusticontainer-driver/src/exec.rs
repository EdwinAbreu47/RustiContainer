use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub fn exec_in_sandbox(
    data_dir: &Path,
    container_name: &str,
    pid: i64,
    command: &str,
) -> Result<ExecResult, String> {
    let sandbox_dir = data_dir.join("sandboxes").join(container_name);
    if !sandbox_dir.exists() {
        fs::create_dir_all(&sandbox_dir).map_err(|e| format!("mkdir sandbox: {e}"))?;
    }

    #[cfg(target_os = "linux")]
    let output = if pid > 0 {
        Command::new("nsenter")
            .args([
                "-t",
                &pid.to_string(),
                "-m",
                "-u",
                "-i",
                "-n",
                "-p",
                "--",
                "/bin/sh",
                "-c",
                command,
            ])
            .output()
            .or_else(|_| {
                Command::new("/bin/sh")
                    .args(["-c", command])
                    .current_dir(&sandbox_dir)
                    .output()
            })
            .map_err(|e| format!("exec failed: {e}"))?
    } else {
        Command::new("/bin/sh")
            .args(["-c", command])
            .current_dir(&sandbox_dir)
            .output()
            .map_err(|e| format!("exec failed: {e}"))?
    };

    #[cfg(not(target_os = "linux"))]
    let output = {
        let _ = pid;
        let mode = std::env::var("RUSTICONTAINER_DRIVER").unwrap_or_else(|_| "auto".to_string());
        if cfg!(target_os = "windows") && mode == "wsl2" {
            let wsl_dir = crate::vm_driver::windows_to_wsl_path(&sandbox_dir.to_string_lossy());
            let inner = format!("cd '{wsl_dir}' && {command}");
            Command::new("wsl.exe")
                .args(["--", "sh", "-c", &inner])
                .output()
                .map_err(|e| format!("wsl exec failed: {e}"))?
        } else if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", command])
                .current_dir(&sandbox_dir)
                .output()
                .map_err(|e| format!("cmd exec failed: {e}"))?
        } else {
            Command::new("/bin/sh")
                .args(["-c", command])
                .current_dir(&sandbox_dir)
                .output()
                .map_err(|e| format!("sh exec failed: {e}"))?
        }
    };

    Ok(ExecResult {
        exit_code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}
