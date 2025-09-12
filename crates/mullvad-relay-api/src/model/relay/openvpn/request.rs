use std::{borrow::Cow, time::Duration};

use mullvad_client::models::WireGuardRelay;
use mullvad_relay_commons::{Filtered, Location, PeerIpResolution, Protocol};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request<'a> {
    pub seed: Option<Cow<'a, str>>,
    #[serde(deserialize_with = "mullvad_relay_commons::seconds")]
    pub frequency: Duration,
    pub locations: Option<Filtered<Cow<'a, [Location]>>>,
    pub owned: Option<bool>,
    pub providers: Option<Filtered<Cow<'a, [Cow<'a, str>]>>>,
    pub ip_resolution: Option<PeerIpResolution>,
    pub port: Option<u16>,
    pub protocol: Option<Protocol>,
}

impl<'a> Request<'a> {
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
