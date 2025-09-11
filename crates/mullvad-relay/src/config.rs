use std::net::SocketAddr;

use pasetors::{keys::SymmetricKey, version4::V4};

#[derive(Debug, Clone)]
pub struct Config {
    pub socket: SocketAddr,
    pub key: SymmetricKey<V4>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    AddrParseError(#[from] std::net::AddrParseError),
    #[error(transparent)]
    Pasetors(#[from] pasetors::errors::Error),
}
