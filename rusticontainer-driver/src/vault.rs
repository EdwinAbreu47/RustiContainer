use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

fn derive_key(master_key: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"rusticontainer-vault-v1:");
    hasher.update(master_key.as_bytes());
    let digest = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    key
}

fn encode_hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}

fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    hex::decode(s.trim()).map_err(|e| format!("hex inválido: {e}"))
}

/// Cifra un secreto usando AES-256-GCM y retorna (ciphertext_hex, nonce_hex).
pub fn vault_encrypt_bytes(master_key: &str, plaintext: &[u8]) -> Result<(String, String), String> {
    let key = derive_key(master_key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("key error: {e}"))?;
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| format!("cifrado fallido: {e}"))?;
    Ok((encode_hex(&ciphertext), encode_hex(&nonce_bytes)))
}

/// Descifra un secreto cifrado con `vault_encrypt_bytes`.
pub fn vault_decrypt_bytes(
    master_key: &str,
    ciphertext_hex: &str,
    nonce_hex: &str,
) -> Result<Vec<u8>, String> {
    let key = derive_key(master_key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("key error: {e}"))?;
    let ct = decode_hex(ciphertext_hex)?;
    let nb = decode_hex(nonce_hex)?;
    if nb.len() != 12 {
        return Err("nonce debe tener 12 bytes".to_string());
    }
    let nonce = Nonce::from_slice(&nb);
    cipher
        .decrypt(nonce, ct.as_ref())
        .map_err(|_| "descifrado fallido (clave o datos inválidos)".to_string())
}

pub fn vault_encrypt_str(master_key: &str, plaintext: &str) -> Result<(String, String), String> {
    vault_encrypt_bytes(master_key, plaintext.as_bytes())
}

pub fn vault_decrypt_str(
    master_key: &str,
    ciphertext_hex: &str,
    nonce_hex: &str,
) -> Result<String, String> {
    let bytes = vault_decrypt_bytes(master_key, ciphertext_hex, nonce_hex)?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 inválido: {e}"))
}

/// Escribe secretos efímeros en `<data_dir>/runtime_secrets/<container_id>/` para inyección en memoria/tmpfs.
pub fn write_ephemeral_secrets(
    data_dir: &Path,
    container_id: &str,
    secrets: &[(String, String)],
) -> Result<String, String> {
    let dir = data_dir.join("runtime_secrets").join(container_id);
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir secrets error: {e}"))?;
    for (name, value) in secrets {
        let safe_name: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        if safe_name.is_empty() {
            continue;
        }
        let path = dir.join(&safe_name);
        fs::write(&path, value.as_bytes()).map_err(|e| format!("write secret error: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
    }
    Ok(dir.to_string_lossy().to_string())
}

pub fn cleanup_ephemeral_secrets(data_dir: &Path, container_id: &str) {
    let dir = data_dir.join("runtime_secrets").join(container_id);
    let _ = fs::remove_dir_all(dir);
}
