use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use tar::Archive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportedLayer {
    pub tag: String,
    pub digest: String,
    pub size_bytes: i64,
    pub local_path: String,
    pub deduplicated: bool,
}

fn compute_sha256(path: &Path) -> Result<(String, u64), String> {
    let mut file = File::open(path).map_err(|e| format!("open archive: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    let mut total: u64 = 0;
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("read archive: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((format!("sha256:{}", hex::encode(hasher.finalize())), total))
}

fn has_unsafe_components(p: &Path) -> bool {
    p.components()
        .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
}

fn validate_symlink_target(rel_entry: &Path, link_target: &Path) -> Result<(), String> {
    if link_target.is_absolute() {
        // En imágenes OCI es común `/bin/busybox`; permitimos rutas absolutas internas siempre que no tengan `..`
        if link_target
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(format!("unsafe symlink target: {}", link_target.display()));
        }
        return Ok(());
    }
    let parent = rel_entry.parent().unwrap_or_else(|| Path::new(""));
    let mut depth: i32 = parent
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count() as i32;
    for comp in link_target.components() {
        match comp {
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return Err(format!(
                        "symlink escapes rootfs: {} -> {}",
                        rel_entry.display(),
                        link_target.display()
                    ));
                }
            }
            Component::Normal(_) => depth += 1,
            _ => {}
        }
    }
    Ok(())
}

fn handle_whiteout(target: &Path, file_name: &str) -> Result<bool, String> {
    if file_name == ".wh..wh..opq" {
        if let Some(parent) = target.parent() {
            let marker = parent.join(".rusticontainer_opaque");
            let _ = fs::write(marker, b"opaque\n");
        }
        return Ok(true);
    }
    if let Some(removed_name) = file_name.strip_prefix(".wh.") {
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
            let victim = parent.join(removed_name);
            if victim.exists() {
                if victim.is_dir() {
                    let _ = fs::remove_dir_all(&victim);
                } else {
                    let _ = fs::remove_file(&victim);
                }
            }
            let wh_log = parent.join(".rusticontainer_whiteouts");
            let _ = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(wh_log)
                .and_then(|mut f| io::Write::write_all(&mut f, format!("{removed_name}\n").as_bytes()));
        }
        return Ok(true);
    }
    Ok(false)
}

fn safe_unpack<R: Read>(archive: &mut Archive<R>, dest_dir: &Path) -> Result<(), String> {
    let entries = archive
        .entries()
        .map_err(|e| format!("read tar entries: {e}"))?;
    for entry_res in entries {
        let mut entry = entry_res.map_err(|e| format!("tar entry: {e}"))?;
        let rel_path = entry
            .path()
            .map_err(|e| format!("tar entry path: {e}"))?
            .into_owned();

        if has_unsafe_components(&rel_path) {
            return Err(format!("unsafe path in tar archive: {}", rel_path.display()));
        }

        let target = dest_dir.join(&rel_path);
        if let Some(fname) = rel_path.file_name().and_then(|s| s.to_str()) {
            if handle_whiteout(&target, fname)? {
                continue;
            }
        }

        let _header_mode = entry.header().mode().ok();
        let entry_type = entry.header().entry_type();
        if entry_type.is_dir() {
            fs::create_dir_all(&target).map_err(|e| format!("mkdir {}: {e}", target.display()))?;
            #[cfg(unix)]
            if let Some(mode) = _header_mode {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&target, fs::Permissions::from_mode(mode | 0o700));
            }
        } else if entry_type.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("mkdir parent: {e}"))?;
            }
            if target.exists() {
                let _ = fs::remove_file(&target);
            }
            let mut out = File::create(&target).map_err(|e| format!("create file: {e}"))?;
            io::copy(&mut entry, &mut out).map_err(|e| format!("extract file: {e}"))?;
            drop(out);
            #[cfg(unix)]
            if let Some(mode) = _header_mode {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&target, fs::Permissions::from_mode(mode));
            }
        } else if entry_type.is_symlink() {
            if let Ok(Some(link_target)) = entry.link_name() {
                let link_owned = link_target.into_owned();
                validate_symlink_target(&rel_path, &link_owned)?;
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("mkdir symlink parent: {e}"))?;
                }
                let _ = fs::remove_file(&target);
                #[cfg(unix)]
                {
                    let _ = std::os::unix::fs::symlink(&link_owned, &target);
                }
                #[cfg(windows)]
                {
                    // En Windows sin Developer Mode, escribir referencia sin abortar
                    if std::os::windows::fs::symlink_file(&link_owned, &target).is_err() {
                        let _ = fs::write(&target, format!("symlink -> {}", link_owned.display()));
                    }
                }
            }
        } else if entry_type.is_hard_link() {
            if let Ok(Some(link_target)) = entry.link_name() {
                let link_owned = link_target.into_owned();
                if !has_unsafe_components(&link_owned) {
                    let src = dest_dir.join(&link_owned);
                    if src.exists() {
                        if let Some(parent) = target.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        let _ = fs::hard_link(&src, &target);
                    }
                }
            }
        }
    }
    Ok(())
}

/// Importa un archivo `.tar` o `.tar.gz` OCI con deduplicación por digest SHA-256.
pub fn import_oci_layer(
    data_dir: &Path,
    tag: &str,
    archive_path: &Path,
) -> Result<ImportedLayer, String> {
    if !archive_path.exists() {
        return Err(format!("archive not found: {}", archive_path.display()));
    }

    let (digest, size_bytes) = compute_sha256(archive_path)?;
    let short_dir = digest.trim_start_matches("sha256:");
    let layer_dir: PathBuf = data_dir.join("layers").join(short_dir);

    if layer_dir.exists() {
        return Ok(ImportedLayer {
            tag: tag.to_string(),
            digest,
            size_bytes: size_bytes as i64,
            local_path: layer_dir.to_string_lossy().to_string(),
            deduplicated: true,
        });
    }

    fs::create_dir_all(&layer_dir).map_err(|e| format!("create layer dir: {e}"))?;
    let file = File::open(archive_path).map_err(|e| format!("open archive: {e}"))?;

    let is_gz = archive_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("gz") || ext.eq_ignore_ascii_case("tgz"))
        .unwrap_or(false);

    if is_gz {
        let dec = GzDecoder::new(file);
        let mut archive = Archive::new(dec);
        if let Err(e) = safe_unpack(&mut archive, &layer_dir) {
            let _ = fs::remove_dir_all(&layer_dir);
            return Err(e);
        }
    } else {
        let mut archive = Archive::new(file);
        if let Err(e) = safe_unpack(&mut archive, &layer_dir) {
            let _ = fs::remove_dir_all(&layer_dir);
            return Err(e);
        }
    }

    Ok(ImportedLayer {
        tag: tag.to_string(),
        digest,
        size_bytes: size_bytes as i64,
        local_path: layer_dir.to_string_lossy().to_string(),
        deduplicated: false,
    })
}
