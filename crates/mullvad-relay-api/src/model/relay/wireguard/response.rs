use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::error::InvalidRelayError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response<'a> {
    pub public_key: Option<Cow<'a, str>>,
    pub endpoint: Cow<'a, str>,
    pub port: u16,
}

impl<'a> Response<'a> {
    pub fn new(
        public_key: impl Into<Cow<'a, str>>,
        endpoint: impl Into<Cow<'a, str>>,
        port: u16,
    ) -> Result<Self, InvalidRelayError> {
        Ok(Self {
            public_key: Some(public_key.into()),
            endpoint: endpoint.into(),
            port,
        })
    }
}
