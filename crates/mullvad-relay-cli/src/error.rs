use std::num::ParseIntError;

use mullvad_relay::config::ConfigError;
use mullvad_relay_commons::{InvalidFilter, InvalidLocation, ParseFilter};
use tokio::task::JoinError;

#[derive(Debug, thiserror::Error)]
pub enum GenerateError {
    #[error(transparent)]
    ParsingLocation(#[from] ParseFilter<InvalidLocation>),
    #[error(transparent)]
    ParsingProviders(#[from] InvalidFilter),
    #[error(transparent)]
    ParseIntError(#[from] ParseIntError),
}
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    JoinError(#[from] JoinError),
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
}
