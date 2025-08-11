use std::{borrow::Cow, time::Duration};

use mullvad_client::models::WireGuardRelay;
use serde::{Deserialize, Serialize};

use crate::model::{Filter, LocationFilter, OutputFormat, PeerIpResolution};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayRequest<'a> {
    pub seed: Option<u64>,
    #[serde(deserialize_with = "crate::model::seconds")]
    pub frequency: Duration,
    pub locations: Option<Filter<Cow<'a, [LocationFilter<'a>]>>>,
    pub owned: Option<bool>,
    pub daita: Option<bool>,
    pub providers: Option<Filter<Cow<'a, [Cow<'a, str>]>>>,
    pub format: Option<OutputFormat>,
    pub allowed_ips: Option<Cow<'a, [Cow<'a, str>]>>,
    pub preshared_key: Option<Cow<'a, str>>,
    #[serde(default, deserialize_with = "crate::model::seconds_optional")]
    pub persistent_keepalive: Option<Duration>,
    pub ip_resolution: Option<PeerIpResolution>,
}
impl<'a> RelayRequest<'a> {
    pub fn resolve_endpoint<'b>(&self, relay: &'b WireGuardRelay) -> Option<&'b String> {
        match self.ip_resolution.unwrap_or_default() {
            PeerIpResolution::PreferIpv6 => {
                relay.ipv6_addr_in.as_ref().or(relay.ipv4_addr_in.as_ref())
            }
            PeerIpResolution::RequireIpv4 => relay.ipv4_addr_in.as_ref(),
            PeerIpResolution::PreferIpv4 => {
                relay.ipv4_addr_in.as_ref().or(relay.ipv6_addr_in.as_ref())
            }
            PeerIpResolution::RequireIpv6 => relay.ipv6_addr_in.as_ref(),
        }
    }
}
