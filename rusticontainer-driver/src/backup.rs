use crate::vault::{vault_decrypt_bytes, vault_encrypt_bytes};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::path::Path;
use tar::{Archive, Builder};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeBackupResult {
    pub volume_name: String,
    pub archive_path: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub encrypted: bool,
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

pub fn backup_volume_archive(
    data_dir: &Path,
    volume_name: &str,
    encrypt_key: Option<&str>,
    timestamp_tag: &str,
) -> Result<VolumeBackupResult, String> {
    let safe_vol = sanitize_name(volume_name);
    let vol_dir = data_dir.join("volumes").join(&safe_vol);
    if !vol_dir.exists() {
        return Err(format!("volumen '{}' no existe en disco", volume_name));
    }

    let backups_dir = data_dir.join("backups").join(&safe_vol);
    fs::create_dir_all(&backups_dir).map_err(|e| format!("mkdir backups error: {e}"))?;

    let mut tar_buf: Vec<u8> = Vec::new();
    {
        let gz = GzEncoder::new(&mut tar_buf, Compression::default());
        let mut tar = Builder::new(gz);
        tar.append_dir_all(".", &vol_dir)
            .map_err(|e| format!("tar append error: {e}"))?;
        let gz = tar.into_inner().map_err(|e| format!("tar finish error: {e}"))?;
        gz.finish().map_err(|e| format!("gzip finish error: {e}"))?;
    }

    let (final_bytes, encrypted, ext) = if let Some(key) = encrypt_key.filter(|k| !k.is_empty()) {
        let (ct_hex, nonce_hex) = vault_encrypt_bytes(key, &tar_buf)?;
        let payload = serde_json::json!({
            "v": 1,
            "alg": "aes-256-gcm",
            "nonce": nonce_hex,
            "ciphertext": ct_hex,
        });
        (
            serde_json::to_vec(&payload).map_err(|e| e.to_string())?,
            true,
            "rcbak.enc",
        )
    } else {
        (tar_buf, false, "tar.gz")
    };

    let mut hasher = Sha256::new();
    hasher.update(&final_bytes);
    let sha256 = hex::encode(hasher.finalize());

    let safe_ts = sanitize_name(timestamp_tag);
    let file_name = format!("{safe_vol}-{safe_ts}.{ext}");
    let out_path = backups_dir.join(file_name);
    fs::write(&out_path, &final_bytes).map_err(|e| format!("write backup error: {e}"))?;

    Ok(VolumeBackupResult {
        volume_name: volume_name.to_string(),
        archive_path: out_path.to_string_lossy().to_string(),
        size_bytes: final_bytes.len() as u64,
        sha256,
        encrypted,
    })
}

pub fn restore_volume_archive(
    data_dir: &Path,
    volume_name: &str,
    archive_path: &Path,
    decrypt_key: Option<&str>,
) -> Result<(), String> {
    let raw = fs::read(archive_path).map_err(|e| format!("read backup error: {e}"))?;
    let tar_gz_bytes = if archive_path
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.ends_with(".rcbak.enc"))
        .unwrap_or(false)
    {
        let key = decrypt_key
            .filter(|k| !k.is_empty())
            .ok_or_else(|| "se requiere clave maestra para restaurar backup cifrado".to_string())?;
        let json: serde_json::Value =
            serde_json::from_slice(&raw).map_err(|e| format!("formato cifrado inválido: {e}"))?;
        let nonce = json["nonce"].as_str().ok_or("nonce faltante")?;
        let ct = json["ciphertext"].as_str().ok_or("ciphertext faltante")?;
        vault_decrypt_bytes(key, ct, nonce)?
    } else {
        raw
    };

    let safe_vol = sanitize_name(volume_name);
    let vol_dir = data_dir.join("volumes").join(&safe_vol);
    if vol_dir.exists() {
        fs::remove_dir_all(&vol_dir).map_err(|e| format!("clean volume error: {e}"))?;
    }
    fs::create_dir_all(&vol_dir).map_err(|e| format!("mkdir volume error: {e}"))?;

    let tmp_gz = data_dir.join("backups").join(format!(".restore-{safe_vol}.tar.gz"));
    fs::write(&tmp_gz, &tar_gz_bytes).map_err(|e| format!("write tmp restore error: {e}"))?;
    let file = File::open(&tmp_gz).map_err(|e| format!("open tmp restore error: {e}"))?;
    let gz = GzDecoder::new(file);
    let mut archive = Archive::new(gz);
    archive
        .unpack(&vol_dir)
        .map_err(|e| format!("unpack backup error: {e}"))?;
    let _ = fs::remove_file(tmp_gz);
    Ok(())
}
