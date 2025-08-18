use std::{
    hash::Hasher,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json,
    response::{IntoResponse, Response},
};
use mullvad_client::{apis::DefaultApi, models::WireGuardRelay};
use rand::{SeedableRng, seq::IndexedRandom};
use rand_chacha::ChaCha12Rng;
use serde::Serialize;

use crate::{
    error::Error,
    model::{Filter, OutputFormat, RelayRequest, WireguardPeer},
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
    let ((((relays, _), _), _), locations) = relays
        .wireguard
        .and_then(|value| {
            value
                .relays
                .zip(value.port_ranges)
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
        )?)
        .into_response())
    }
}

pub fn resolve<'a, AllowedIps>(
    format: OutputFormat,
    peer: WireguardPeer<'a, AllowedIps>,
) -> Result<Response, Error>
where
    AllowedIps: IntoIterator<Item: AsRef<str>> + Clone + Serialize,
{
    match format {
        OutputFormat::Json => Ok(Json(peer).into_response()),
        OutputFormat::Wireguard => {
            let mut output = String::new();
            peer.to_profile(&mut output)?;
            Ok(output.into_response())
        }
    }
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
