use std::{
    hash::Hasher,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json,
    response::{IntoResponse, Response},
};
use mullvad_client::{apis::DefaultApi, models::WireGuardRelay};
use rand::{Rng, SeedableRng, seq::IndexedRandom};
use rand_chacha::ChaCha12Rng;

use crate::{
    error::Error,
    model::{Filter, RelayRequest, WireguardPeer},
    mullvad::LocationMap,
};

pub async fn handle<Client: DefaultApi>(
    request: RelayRequest<'_>,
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
    let ((((relays, port_ranges), _), _), locations) = relays
        .wireguard
        .and_then(|value| {
            value
                .relays
                .zip(value.port_ranges.map(|port_ranges| {
                    port_ranges
                        .into_iter()
                        .filter_map(|range| {
                            let start = *(range.get(0)?) as u16;
                            let end = *(range.get(1)?) as u16;
                            Some((start, end))
                        })
                        .collect::<Vec<_>>()
                }))
                .zip(value.ipv4_gateway)
                .zip(value.ipv6_gateway)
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
        if port_ranges
            .iter()
            .any(|(start, end)| port >= *start && port <= *end)
        {
            port
        } else {
            return Err(Error::PortOutOfRange(port));
        }
    } else {
        choose_port(port_ranges, &mut rng)?
    };
    if let Some(allowed_ips) = &request.allowed_ips {
        Ok(Json(WireguardPeer::from_relay(
            relay
                .public_key
                .as_ref()
                .ok_or(super::Error::MissingPublicKey)?,
            request
                .resolve_endpoint(&relay)
                .ok_or(super::Error::MissingEndpoint)?,
            request.preshared_key,
            allowed_ips.as_ref(),
            request.persistent_keepalive,
            port,
        )?)
        .into_response())
    } else {
        Ok(Json(WireguardPeer::from_relay(
            relay
                .public_key
                .as_ref()
                .ok_or(super::Error::MissingPublicKey)?,
            request
                .resolve_endpoint(&relay)
                .ok_or(super::Error::MissingEndpoint)?,
            request.preshared_key,
            ["0.0.0.0", "::/0"],
            request.persistent_keepalive,
            port,
        )?)
        .into_response())
    }
}
fn choose_port<R>(ports: Vec<(u16, u16)>, rng: &mut R) -> Result<u16, Error>
where
    R: Rng + ?Sized,
{
    let port = ports
        .choose_weighted(rng, |(start, end)| *end - *start + 1)
        .map(|(start, end)| rng.random_range(*start..=*end))?;

    Ok(port)
}

impl<'a> RelayRequest<'a> {
    pub fn filter(&self, relay: &WireGuardRelay, locations: &LocationMap) -> bool {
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
            .daita
            .is_some_and(|value| value != relay.daita.unwrap_or(false))
        {
            return false;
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
