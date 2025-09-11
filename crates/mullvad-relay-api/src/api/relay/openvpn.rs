use std::{
    hash::Hasher,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json,
    response::{IntoResponse, Response},
};
use mullvad_client::{apis::DefaultApi, models::OpenVpnRelay};
use rand::{SeedableRng, seq::IndexedRandom};
use rand_chacha::ChaCha12Rng;

use crate::{error::Error, model::Filter, mullvad::LocationMap};

pub async fn handle<Client: DefaultApi>(
    request: crate::model::relay::openvpn::Request<'_>,
    client: &Client,
) -> Result<Response, Error> {
    let relays = client.v1_relays_get().await?;
    let mut rng = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .checked_div(request.frequency.as_secs())
        .map_or_else(
            || ChaCha12Rng::from_os_rng(),
            |seed| {
                ChaCha12Rng::seed_from_u64(
                    seed + request
                        .seed
                        .as_ref()
                        .map(|value| {
                            let mut hasher = std::hash::DefaultHasher::new();
                            hasher.write(value.as_bytes());
                            hasher.finish()
                        })
                        .unwrap_or_default(),
                )
            },
        );
    let target_protocol = request.protocol.unwrap_or_default();

    let ((relays, ports), locations) =
        relays
            .openvpn
            .and_then(|value| {
                value.relays.zip(value.ports.map(|ports| {
                    ports
                        .into_iter()
                        .filter_map(|port| {
                            let (port, protocol) =
                                port.port.map(|port| port as u16).zip(port.protocol)?;
                            match target_protocol {
                                crate::model::relay::openvpn::Protocol::Both => Some(port),
                                crate::model::relay::openvpn::Protocol::Udp => {
                                    if protocol == "udp" { Some(port) } else { None }
                                }
                                crate::model::relay::openvpn::Protocol::Tcp => {
                                    if protocol == "tcp" { Some(port) } else { None }
                                }
                            }
                        })
                        .collect::<Vec<_>>()
                }))
            })
            .zip(relays.locations)
            .ok_or_else(|| Error::RelaysUnavailable)?;
    let relay = relays
        .into_iter()
        .filter(|relay| request.filter(relay, &locations))
        .collect::<Vec<_>>()
        .choose_weighted(&mut rng, |relay| relay.weight.unwrap_or_default())?
        .clone();

    let port = if let Some(port) = request.port {
        if ports.iter().any(|target| *target == port) {
            port
        } else {
            return Err(Error::PortOutOfRange(port));
        }
    } else {
        *ports.choose(&mut rng).ok_or(Error::PortUnavailable)?
    };
    Ok(Json(crate::model::relay::openvpn::Response::new(
        relay.ipv4_addr_in.ok_or(super::Error::MissingEndpoint)?,
        port,
    )?)
    .into_response())
}

impl<'a> crate::model::relay::openvpn::Request<'a> {
    pub fn filter(&self, relay: &OpenVpnRelay, locations: &LocationMap) -> bool {
        if relay.active.is_none_or(|value| !value) {
            return false;
        }

        if let Some(location_filters) = &self.locations {
            if let Some((country, city)) = relay
                .location
                .as_ref()
                .and_then(|value| locations.get(value))
                .and_then(|value| value.country.as_ref().zip(value.city.as_ref()))
            {
                match location_filters {
                    Filter::Blacklist(filters) => {
                        if !filters.iter().all(|filter| {
                            filter.country != *country
                                && filter.city.as_ref().is_none_or(|value| value != city)
                        }) {
                            return false;
                        }
                    }
                    Filter::Whitelist(filters) => {
                        if !filters.iter().all(|filter| {
                            filter.country == *country
                                && filter.city.as_ref().is_none_or(|value| value == city)
                        }) {
                            return false;
                        }
                    }
                }
            } else {
                return false;
            }
        }
        if let Some(provider_filters) = &self.providers {
            if let Some(provider) = relay.provider.as_ref() {
                match provider_filters {
                    Filter::Blacklist(filters) => {
                        if !filters.iter().all(|filter| filter != provider) {
                            return false;
                        }
                    }
                    Filter::Whitelist(filters) => {
                        if !filters.iter().all(|filter| filter == provider) {
                            return false;
                        }
                    }
                }
            } else {
                return false;
            }
        }
        if self
            .owned
            .is_some_and(|value| relay.owned.is_some_and(|relay| value != relay))
        {
            return false;
        }

        true
    }
}
