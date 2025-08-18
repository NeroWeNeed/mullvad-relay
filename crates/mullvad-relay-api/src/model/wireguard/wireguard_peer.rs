use std::{borrow::Cow, time::Duration};

use serde::{Deserialize, Serialize};

use crate::error::InvalidRelayError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireguardPeer<'a, AllowedIps> {
    pub public_key: Cow<'a, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preshared_key: Option<Cow<'a, str>>,
    pub allowed_ips: AllowedIps,
    pub endpoint: Cow<'a, str>,
    pub port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistent_keepalive: Option<Duration>,
}
impl<'a, AllowedIps> WireguardPeer<'a, AllowedIps>
where
    AllowedIps: IntoIterator<Item: AsRef<str>> + Clone,
{
    pub fn from_relay(
        public_key: impl Into<Cow<'a, str>>,
        endpoint: impl Into<Cow<'a, str>>,
        preshared_key: Option<impl Into<Cow<'a, str>>>,
        allowed_ips: AllowedIps,
        persistent_keepalive: Option<Duration>,
        port: u16,
    ) -> Result<Self, InvalidRelayError> {
        Ok(Self {
            public_key: public_key.into(),
            preshared_key: preshared_key.map(|value| value.into()),
            allowed_ips,
            endpoint: endpoint.into(),
            persistent_keepalive,
            port,
        })
    }
}
