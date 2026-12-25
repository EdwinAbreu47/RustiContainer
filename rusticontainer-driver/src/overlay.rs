use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct OverlayLayout {
    pub container_name: String,
    pub lower_dirs: Vec<PathBuf>,
    pub upper_dir: PathBuf,
    pub work_dir: PathBuf,
    pub merged_dir: PathBuf,
    pub mounted: bool,
}

impl OverlayLayout {
    pub fn for_container(data_dir: &Path, name: &str, layers: &[String]) -> Self {
        let base = data_dir.join("sandboxes").join(name).join("overlay");
        let lower_dirs: Vec<PathBuf> = layers
            .iter()
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .collect();
        Self {
            container_name: name.to_string(),
            lower_dirs,
            upper_dir: base.join("upper"),
            work_dir: base.join("work"),
            merged_dir: base.join("merged"),
            mounted: false,
        }
    }
}

pub fn mount_overlay(layout: &mut OverlayLayout) -> Result<PathBuf, String> {
    fs::create_dir_all(&layout.upper_dir).map_err(|e| format!("create upperdir: {e}"))?;
    fs::create_dir_all(&layout.work_dir).map_err(|e| format!("create workdir: {e}"))?;
    fs::create_dir_all(&layout.merged_dir).map_err(|e| format!("create mergeddir: {e}"))?;

    if layout.lower_dirs.is_empty() {
        return Ok(layout.merged_dir.clone());
    }

    #[cfg(target_os = "linux")]
    {
        let lower = layout
            .lower_dirs
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(":");
        let opts = format!(
            "lowerdir={},upperdir={},workdir={}",
            lower,
            layout.upper_dir.display(),
            layout.work_dir.display()
        );
        nix::mount::mount(
            Some("overlay"),
            &layout.merged_dir,
            Some("overlay"),
            nix::mount::MsFlags::empty(),
            Some(opts.as_str()),
        )
        .map_err(|e| format!("mount overlayfs: {e}"))?;
        layout.mounted = true;
    }

    Ok(layout.merged_dir.clone())
}

pub fn umount_overlay(layout: &mut OverlayLayout) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if layout.mounted {
        let _ = nix::mount::umount2(&layout.merged_dir, nix::mount::MntFlags::MNT_DETACH);
        layout.mounted = false;
    }
    let _ = layout;
    Ok(())
}
