use std::{net::SocketAddr, sync::Arc};

use chacha20::ChaCha20;

pub struct Config {
    pub socket: SocketAddr,
    pub key: Option<Arc<ChaCha20>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    AddrParseError(#[from] std::net::AddrParseError),
}
