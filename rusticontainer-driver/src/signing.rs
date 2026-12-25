use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigningKeypair {
    pub public_key_hex: String,
    pub secret_key_hex: String,
}

pub fn generate_ed25519_keypair() -> SigningKeypair {
    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();
    SigningKeypair {
        public_key_hex: hex::encode(verifying_key.to_bytes()),
        secret_key_hex: hex::encode(signing_key.to_bytes()),
    }
}

pub fn sign_sha256_digest(digest: &str, secret_key_hex: &str) -> Result<String, String> {
    let sec_bytes = hex::decode(secret_key_hex).map_err(|e| format!("invalid secret hex: {e}"))?;
    let sec_arr: [u8; 32] = sec_bytes
        .try_into()
        .map_err(|_| "secret key must be 32 bytes".to_string())?;
    let signing_key = SigningKey::from_bytes(&sec_arr);
    let sig = signing_key.sign(digest.as_bytes());
    Ok(hex::encode(sig.to_bytes()))
}

pub fn verify_sha256_signature(
    digest: &str,
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<bool, String> {
    let pub_bytes = hex::decode(public_key_hex).map_err(|e| format!("invalid public hex: {e}"))?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| "public key must be 32 bytes".to_string())?;
    let verifying_key =
        VerifyingKey::from_bytes(&pub_arr).map_err(|e| format!("invalid public key: {e}"))?;

    let sig_bytes = hex::decode(signature_hex).map_err(|e| format!("invalid sig hex: {e}"))?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "signature must be 64 bytes".to_string())?;
    let sig = Signature::from_bytes(&sig_arr);

    Ok(verifying_key.verify(digest.as_bytes(), &sig).is_ok())
}
