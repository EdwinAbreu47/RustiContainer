use std::fs;
use std::path::{Path, PathBuf};

pub fn ensure_volume_dir(data_dir: &Path, name: &str) -> Result<PathBuf, String> {
    if name.contains("..") || name.contains('/') || name.contains('\\') || name.trim().is_empty() {
        return Err("invalid volume name".to_string());
    }
    let dir = data_dir.join("volumes").join(name);
    fs::create_dir_all(&dir).map_err(|e| format!("create volume dir: {e}"))?;
    Ok(dir)
}

pub fn remove_volume_dir(data_dir: &Path, name: &str) -> Result<(), String> {
    let dir = data_dir.join("volumes").join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("remove volume dir: {e}"))?;
    }
    Ok(())
}

pub fn bind_volume_into_sandbox(
    data_dir: &Path,
    container_name: &str,
    vol_spec: &str,
) -> Result<(), String> {
    let (vol_name, target_rel) = match vol_spec.split_once(':') {
        Some((v, t)) => (v.trim(), t.trim().trim_start_matches('/')),
        None => return Ok(()),
    };
    if vol_name.is_empty() || target_rel.is_empty() || target_rel.contains("..") {
        return Err(format!("invalid volume mount spec: {vol_spec}"));
    }
    let src = ensure_volume_dir(data_dir, vol_name)?;
    let dst = data_dir
        .join("sandboxes")
        .join(container_name)
        .join("mounts")
        .join(target_rel);

    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir mount parent: {e}"))?;
    }

    #[cfg(target_os = "linux")]
    {
        fs::create_dir_all(&dst).map_err(|e| format!("mkdir mount target: {e}"))?;
        let _ = nix::mount::mount(
            Some(&src),
            &dst,
            None::<&str>,
            nix::mount::MsFlags::MS_BIND,
            None::<&str>,
        );
    }

    #[cfg(not(target_os = "linux"))]
    {
        if !dst.exists() {
            let _ = fs::create_dir_all(&dst);
            let _ = fs::write(
                dst.join(".volume_ref"),
                format!("mounted from {}", src.display()),
            );
        }
    }

    Ok(())
}
