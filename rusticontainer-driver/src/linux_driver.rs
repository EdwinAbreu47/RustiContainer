#[cfg(target_os = "linux")]
use crate::driver::{ContainerDriver, ContainerRuntimeState, ContainerSpec};
#[cfg(target_os = "linux")]
use crate::network::{allocate_network, attach_linux_veth, release_network};
#[cfg(target_os = "linux")]
use crate::overlay::{mount_overlay, umount_overlay, OverlayLayout};
#[cfg(target_os = "linux")]
use nix::sched::{unshare, CloneFlags};
#[cfg(target_os = "linux")]
use nix::sys::signal::{kill, Signal};
#[cfg(target_os = "linux")]
use nix::unistd::Pid;
#[cfg(target_os = "linux")]
use once_cell::sync::Lazy;
#[cfg(target_os = "linux")]
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::fs::{self, OpenOptions};
#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::process::{Child, Command, Stdio};
#[cfg(target_os = "linux")]
use std::sync::Mutex;
#[cfg(target_os = "linux")]
use sysinfo::{Pid as SysPid, System};

#[cfg(target_os = "linux")]
static LINUX_OVERLAYS: Lazy<Mutex<HashMap<String, OverlayLayout>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[cfg(target_os = "linux")]
static LINUX_CHILDREN: Lazy<Mutex<HashMap<String, Child>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[cfg(target_os = "linux")]
pub struct LinuxNativeDriver {
    data_dir: PathBuf,
}

#[cfg(target_os = "linux")]
impl LinuxNativeDriver {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    fn setup_cgroup_v2(&self, name: &str, pid: u32, cpu_limit: f64, memory_limit_mb: i64) {
        let cg_dir = PathBuf::from("/sys/fs/cgroup/rusticontainer").join(name);
        if fs::create_dir_all(&cg_dir).is_ok() {
            let quota_us = ((cpu_limit.max(0.01)) * 100_000.0) as u64;
            let _ = fs::write(cg_dir.join("cpu.max"), format!("{quota_us} 100000\n"));
            let mem_bytes = (memory_limit_mb.max(16) as u64) * 1024 * 1024;
            let _ = fs::write(cg_dir.join("memory.max"), format!("{mem_bytes}\n"));
            let _ = fs::write(cg_dir.join("cgroup.procs"), format!("{pid}\n"));
        }
    }
}

#[cfg(target_os = "linux")]
impl ContainerDriver for LinuxNativeDriver {
    fn mode_name(&self) -> &'static str {
        "linux-native"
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

        let mut overlay_rootfs = spec.rootfs_path.clone();
        if !spec.layer_paths.is_empty() {
            let mut layout = OverlayLayout::for_container(&self.data_dir, &spec.name, &spec.layer_paths);
            if let Ok(merged) = mount_overlay(&mut layout) {
                overlay_rootfs = Some(merged.to_string_lossy().to_string());
                if let Ok(mut ov) = LINUX_OVERLAYS.lock() {
                    ov.insert(spec.name.clone(), layout);
                }
            }
        }
        let rootfs = overlay_rootfs;
        let sec_profile = spec.security_profile.clone();
        let net_mode = crate::network::resolve_network_mode(&spec.env_json);
        let isolate_net = net_mode != "host";
        let is_bridge_net = net_mode == "bridge";
        let workdir_opt = crate::driver::resolve_working_dir(&spec.env_json);
        let env_map: HashMap<String, String> =
            serde_json::from_str(&spec.env_json).unwrap_or_default();
        let volumes_json = env_map
            .get("RUSTICONTAINER_VOLUMES_JSON")
            .cloned()
            .unwrap_or_else(|| "[]".to_string());
        let ports_json = env_map
            .get("RUSTICONTAINER_PORTS_JSON")
            .cloned()
            .unwrap_or_else(|| "[]".to_string());
        let volume_specs: Vec<String> = serde_json::from_str(&volumes_json).unwrap_or_default();
        let data_dir_for_vols = self.data_dir.clone();

        let shell_args = crate::driver::split_command_shell(&spec.command);
        let has_shell_ops = spec.command.contains("&&")
            || spec.command.contains("||")
            || spec.command.contains('|')
            || spec.command.contains('>');

        let mut cmd = if !has_shell_ops && !shell_args.is_empty() {
            let mut c = Command::new(&shell_args[0]);
            if shell_args.len() > 1 {
                c.args(&shell_args[1..]);
            }
            c
        } else {
            let mut c = Command::new("/bin/sh");
            c.arg("-c").arg(&spec.command);
            c
        };

        cmd.current_dir(&sandbox_dir)
            .stdout(Stdio::from(stdout_file))
            .stderr(Stdio::from(stderr_file))
            .env_clear()
            .env("PATH", "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin")
            .env("HOME", "/root")
            .env("TERM", "xterm");

        for (k, v) in &env_map {
            if !k.starts_with("RUSTICONTAINER_") {
                cmd.env(k, v);
            }
        }

        unsafe {
            cmd.pre_exec(move || {
                let mut flags = CloneFlags::CLONE_NEWUTS
                    | CloneFlags::CLONE_NEWIPC
                    | CloneFlags::CLONE_NEWNS;
                if isolate_net {
                    flags |= CloneFlags::CLONE_NEWNET;
                }
                if let Err(e) = unshare(flags) {
                    if isolate_net {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::PermissionDenied,
                            format!("unshare netns failed: {e}"),
                        ));
                    }
                }
                if let Some(ref rf) = rootfs {
                    for vspec in &volume_specs {
                        if let Some((host_raw, cont_raw)) = vspec.split_once(':') {
                            let host_trim = host_raw.trim();
                            let cont_trim = cont_raw.split(':').next().unwrap_or(cont_raw).trim();
                            if !host_trim.is_empty() && !cont_trim.is_empty() && !cont_trim.contains("..") {
                                let host_path = if host_trim.starts_with('/') {
                                    PathBuf::from(host_trim)
                                } else {
                                    data_dir_for_vols.join("volumes").join(host_trim)
                                };
                                if host_path.exists() {
                                    let target = PathBuf::from(rf).join(cont_trim.trim_start_matches('/'));
                                    if host_path.is_dir() {
                                        let _ = fs::create_dir_all(&target);
                                    } else if let Some(p) = target.parent() {
                                        let _ = fs::create_dir_all(p);
                                        if !target.exists() {
                                            let _ = fs::write(&target, b"");
                                        }
                                    }
                    let _ = nix::mount::mount(
                        Some(&host_path),
                        &target,
                        None::<&str>,
                        nix::mount::MsFlags::MS_BIND | nix::mount::MsFlags::MS_REC,
                        None::<&str>,
                    );
                                }
                            }
                        }
                    }
                    if is_bridge_net {
                        let etc_dir = PathBuf::from(rf).join("etc");
                        let _ = fs::create_dir_all(&etc_dir);
                        let _ = fs::write(
                            etc_dir.join("resolv.conf"),
                            "nameserver 10.47.0.1\nnameserver 1.1.1.1\noptions ndots:0\n",
                        );
                    }
                    let _ = nix::unistd::chroot(rf.as_str());
                    let target_wd = workdir_opt.as_deref().unwrap_or("/");
                    if std::env::set_current_dir(target_wd).is_err() {
                        let _ = std::env::set_current_dir("/");
                    }
                }
                let _ = crate::seccomp::apply_seccomp_profile(&sec_profile);
                Ok(())
            });
        }

        let child = cmd.spawn().map_err(|e| format!("spawn linux container: {e}"))?;
        let pid = child.id();
        self.setup_cgroup_v2(&spec.name, pid, spec.cpu_limit, spec.memory_limit_mb);
        if net_mode == "bridge" {
            if let Ok(lease) = allocate_network(&spec.name) {
                attach_linux_veth(&spec.name, pid, &lease.ip_address);
                crate::network::publish_container_ports(&spec.name, &lease.ip_address, &ports_json);
            }
        }

        let mut guard = LINUX_CHILDREN
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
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
        let mut guard = LINUX_CHILDREN
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
        if let Some(mut child) = guard.remove(name) {
            let pid = Pid::from_raw(child.id() as i32);
            let _ = kill(pid, Signal::SIGTERM);
            let _ = child.kill();
            let _ = child.wait();
        }
        release_network(name);
        if let Ok(mut ov) = LINUX_OVERLAYS.lock() {
            if let Some(mut layout) = ov.remove(name) {
                let _ = umount_overlay(&mut layout);
            }
        }
        Ok(())
    }

    fn status(&self, name: &str) -> Result<ContainerRuntimeState, String> {
        let mut guard = LINUX_CHILDREN
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
        if let Some(child) = guard.get_mut(name) {
            match child.try_wait() {
                Ok(None) => {
                    let pid = child.id();
                    let mut sys = System::new();
                    sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[SysPid::from_u32(pid)]), true);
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
