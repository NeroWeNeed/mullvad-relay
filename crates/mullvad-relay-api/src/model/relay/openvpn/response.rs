use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::error::InvalidRelayError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response<'a> {
    pub endpoint: Cow<'a, str>,
    pub port: u16,
}

impl<'a> Response<'a> {
    pub fn new(endpoint: impl Into<Cow<'a, str>>, port: u16) -> Result<Self, InvalidRelayError> {
        Ok(Self {
            endpoint: endpoint.into(),
            port,
        })
    }
}
