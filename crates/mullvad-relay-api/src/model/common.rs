use std::{borrow::Cow, time::Duration};

use serde::{Deserialize, Deserializer, Serialize, de};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FromSeconds(#[serde(deserialize_with = "seconds")] Duration);

pub(crate) fn seconds<'de, D, E>(deserializer: D) -> Result<Duration, D::Error>
where
    D: Deserializer<'de, Error = E>,
    E: de::Error,
{
    let str: &str = Deserialize::deserialize(deserializer)?;
    let seconds = str.parse::<u64>().map_err(E::custom)?;
    Ok(Duration::from_secs(seconds))
}
pub(crate) fn seconds_optional<'de, D, E>(deserializer: D) -> Result<Option<Duration>, D::Error>
where
    D: Deserializer<'de, Error = E>,
    E: de::Error,
{
    Option::<FromSeconds>::deserialize(deserializer).map(|value| value.map(|value| value.0))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Json,
    Wireguard,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PeerIpResolution {
    #[default]
    PreferIpv6,
    RequireIpv4,
    PreferIpv4,
    RequireIpv6,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LocationFilter<'a> {
    pub country: Cow<'a, str>,
    pub city: Option<Cow<'a, str>>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Filter<T> {
    Blacklist(T),
    Whitelist(T),
}
