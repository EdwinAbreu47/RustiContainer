use crate::driver::{ContainerDriver, ContainerRuntimeState, ContainerSpec};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicroVmCapabilities {
    pub kvm_available: bool,
    pub firecracker_available: bool,
    pub arch: String,
    pub recommended_mode: String,
}

pub fn detect_microvm_capabilities() -> MicroVmCapabilities {
    let kvm_available = cfg!(target_os = "linux") && Path::new("/dev/kvm").exists();
    let fc_path = Path::new("/usr/local/bin/firecracker").exists()
        || Path::new("/usr/bin/firecracker").exists();
    let recommended_mode = if kvm_available && fc_path {
        "microvm-firecracker".to_string()
    } else if cfg!(target_os = "linux") {
        "linux-native".to_string()
    } else {
        "process-sandbox".to_string()
    };

    MicroVmCapabilities {
        kvm_available,
        firecracker_available: fc_path,
        arch: std::env::consts::ARCH.to_string(),
        recommended_mode,
    }
}

pub fn build_firecracker_config(spec: &ContainerSpec, rootfs_img: &str) -> serde_json::Value {
    let vcpu = (spec.cpu_limit.ceil() as i64).max(1);
    let mem = spec.memory_limit_mb.max(64);
    serde_json::json!({
        "boot-source": {
            "kernel_image_path": "/var/lib/rusticontainer/vmlinux.bin",
            "boot_args": "console=ttyS0 reboot=k panic=1 pci=off"
        },
        "drives": [{
            "drive_id": "rootfs",
            "path_on_host": rootfs_img,
            "is_root_device": true,
            "is_read_only": false
        }],
        "machine-config": {
            "vcpu_count": vcpu,
            "mem_size_mib": mem,
            "smt": false
        }
    })
}

pub struct MicroVmDriver {
    data_dir: PathBuf,
}

impl MicroVmDriver {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }
}

impl ContainerDriver for MicroVmDriver {
    fn mode_name(&self) -> &'static str {
        "microvm-firecracker"
    }

    fn start(&self, spec: &ContainerSpec) -> Result<ContainerRuntimeState, String> {
        let vm_dir = self.data_dir.join("microvms").join(&spec.name);
        fs::create_dir_all(&vm_dir).map_err(|e| format!("mkdir microvm: {e}"))?;
        let cfg = build_firecracker_config(
            spec,
            spec.rootfs_path
                .as_deref()
                .unwrap_or("/var/lib/rusticontainer/rootfs.ext4"),
        );
        let cfg_path = vm_dir.join("firecracker.json");
        fs::write(
            &cfg_path,
            serde_json::to_string_pretty(&cfg).unwrap_or_default(),
        )
        .map_err(|e| format!("write firecracker config: {e}"))?;

        let caps = detect_microvm_capabilities();
        if !caps.kvm_available || !caps.firecracker_available {
            return Err("Firecracker/KVM no disponible en este host (/dev/kvm o firecracker faltante)".to_string());
        }

        Ok(ContainerRuntimeState {
            name: spec.name.clone(),
            running: true,
            pid: 0,
            cpu_percent: 0.0,
            memory_mb: 0.0,
            driver_mode: self.mode_name().to_string(),
        })
    }

    fn stop(&self, _name: &str) -> Result<(), String> {
        Ok(())
    }

    fn status(&self, name: &str) -> Result<ContainerRuntimeState, String> {
        Ok(ContainerRuntimeState {
            name: name.to_string(),
            running: false,
            pid: 0,
            cpu_percent: 0.0,
            memory_mb: 0.0,
            driver_mode: self.mode_name().to_string(),
        })
    }

    fn read_logs(&self, _name: &str, _tail: usize) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }
}
