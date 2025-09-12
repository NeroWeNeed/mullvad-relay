use chacha20::{ChaCha20, cipher::KeyIvInit};
use serde::{Deserialize, Serialize};

pub mod openvpn;
pub mod wireguard;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenRequest {
    token: String,
}
pub fn chacha20(key: Vec<u8>) -> Result<ChaCha20, std::io::Error> {
    let key: [u8; 32] = key
        .try_into()
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid key"))?;
    let nonce = [0u8; 12];
    Ok(ChaCha20::new(&key.into(), &nonce.into()))
}
