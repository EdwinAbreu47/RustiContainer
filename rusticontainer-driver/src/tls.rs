use once_cell::sync::Lazy;
use rcgen::generate_simple_self_signed;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsCertResult {
    pub domain: String,
    pub cert_path: String,
    pub key_path: String,
    pub mode: String,
}

static ACME_CHALLENGES: Lazy<Mutex<HashMap<String, String>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn issue_local_tls_cert(data_dir: &Path, domain: &str) -> Result<TlsCertResult, String> {
    let clean_domain = domain.trim();
    if clean_domain.is_empty() {
        return Err("dominio TLS obligatorio".to_string());
    }
    let safe_dir: String = clean_domain
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    let cert_dir = data_dir.join("certs").join(&safe_dir);
    fs::create_dir_all(&cert_dir).map_err(|e| format!("mkdir certs error: {e}"))?;

    let certified = generate_simple_self_signed(vec![clean_domain.to_string()])
        .map_err(|e| format!("rcgen error: {e}"))?;
    let cert_pem = certified.cert.pem();
    let key_pem = certified.key_pair.serialize_pem();

    let cert_path = cert_dir.join("fullchain.pem");
    let key_path = cert_dir.join("privkey.pem");
    fs::write(&cert_path, cert_pem).map_err(|e| format!("write cert error: {e}"))?;
    fs::write(&key_path, key_pem).map_err(|e| format!("write key error: {e}"))?;

    Ok(TlsCertResult {
        domain: clean_domain.to_string(),
        cert_path: cert_path.to_string_lossy().to_string(),
        key_path: key_path.to_string_lossy().to_string(),
        mode: "self-signed".to_string(),
    })
}

pub fn store_acme_challenge(token: &str, key_auth: &str) {
    if let Ok(mut map) = ACME_CHALLENGES.lock() {
        map.insert(token.trim().to_string(), key_auth.trim().to_string());
    }
}

pub fn get_acme_challenge(token: &str) -> Option<String> {
    ACME_CHALLENGES
        .lock()
        .ok()
        .and_then(|map| map.get(token.trim()).cloned())
}
