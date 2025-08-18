use std::{borrow::Cow, fmt::Write, time::Duration};

use serde::{Deserialize, Serialize};

use crate::error::InvalidRelayError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireguardPeer<'a, AllowedIps> {
    pub public_key: Cow<'a, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preshared_key: Option<Cow<'a, str>>,
    pub allowed_ips: AllowedIps,
    pub endpoint: Cow<'a, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistent_keepalive: Option<Duration>,
}
impl<'a, AllowedIps> WireguardPeer<'a, AllowedIps>
where
    AllowedIps: IntoIterator<Item: AsRef<str>> + Clone,
{
    pub fn to_profile<Output: Write>(&self, output: &mut Output) -> std::fmt::Result {
        output.write_fmt(format_args!("[Peer]\n"))?;
        output.write_fmt(format_args!("PublicKey = {}\n", self.public_key))?;
        if let Some(value) = &self.preshared_key {
            output.write_fmt(format_args!("PresharedKey = {}\n", value))?;
        }
        output.write_fmt(format_args!("Endpoint = {}\n", self.endpoint))?;
        if let Some(value) = &self.persistent_keepalive {
            output.write_fmt(format_args!("PersistentKeepalive = {}\n", value.as_secs()))?;
        }
        let mut allowed_ips_buffer = String::new();
        let mut iter = self.allowed_ips.clone().into_iter().peekable();
        while let Some(next) = iter.next() {
            allowed_ips_buffer.push_str(next.as_ref());
            if iter.peek().is_some() {
                allowed_ips_buffer.push_str(", ");
            }
        }
        output.write_fmt(format_args!("AllowedIPs = {allowed_ips_buffer}\n",))?;
        Ok(())
    }
    pub fn from_relay(
        public_key: impl Into<Cow<'a, str>>,
        endpoint: impl Into<Cow<'a, str>>,
        preshared_key: Option<impl Into<Cow<'a, str>>>,
        allowed_ips: AllowedIps,
        persistent_keepalive: Option<Duration>,
    ) -> Result<Self, InvalidRelayError> {
        Ok(Self {
            public_key: public_key.into(),
            preshared_key: preshared_key.map(|value| value.into()),
            allowed_ips: allowed_ips,
            endpoint: endpoint.into(),
            persistent_keepalive: persistent_keepalive,
        })
    }
}
