use std::{num::ParseIntError, time::SystemTimeError};

use hyper::StatusCode;
use rand::seq::WeightError;
use serde::{Deserialize, Serialize};

use crate::api;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("error with mullvad client: {0:?}")]
    MullvadClient(mullvad_client::apis::Error),
    #[error(transparent)]
    Internal(#[from] SystemTimeError),
    #[error("relays are unavailable")]
    RelaysUnavailable,
    #[error(transparent)]
    InvalidRelay(#[from] InvalidRelayError),
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Fmt(#[from] std::fmt::Error),
    #[error(transparent)]
    ParseIntError(#[from] ParseIntError),
    #[error(transparent)]
    WeightError(#[from] WeightError),
    #[error(transparent)]
    ApiEndpointRelay(#[from] api::relay::Error),
    #[error("port is out of range: {0}")]
    PortOutOfRange(u16),
    #[error("no ports match the provided criteria")]
    PortUnavailable,
}
impl From<mullvad_client::apis::Error> for Error {
    fn from(value: mullvad_client::apis::Error) -> Self {
        Self::MullvadClient(value)
    }
}
impl From<Error> for StatusCode {
    fn from(value: Error) -> Self {
        match value {
            Error::MullvadClient(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Error::ParseIntError(_) => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, thiserror::Error)]
pub enum InvalidRelayError {
    #[error("relay is missing public key")]
    MissingPublicKey,
    #[error("relay is missing ipv4 endpoint")]
    MissingIpv4,
    #[error("relay is missing ipv6 endpoint")]
    MissingIpv6,
    #[error("relay is missing ipv4 and ipv6 endpoint")]
    MissingEndpoint,
}
