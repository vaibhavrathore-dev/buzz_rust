use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use getrandom::fill;
use sha2::{Digest, Sha256, digest};

pub fn generate_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 32];
    fill(&mut bytes)?;
    let encoded = URL_SAFE_NO_PAD.encode(&bytes);
    Ok(encoded)
}

pub fn hash_token(token: &str) -> Vec<u8> {
    let digest = Sha256::digest(token.as_bytes());
    let hash = digest.to_vec();
    hash
}
