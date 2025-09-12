use std::{num::ParseIntError, time::Duration};

use serde::{Deserialize, Deserializer, Serialize, de};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FromSeconds(#[serde(deserialize_with = "seconds")] Duration);

pub fn seconds<'de, D, E>(deserializer: D) -> Result<Duration, D::Error>
where
    D: Deserializer<'de, Error = E>,
    E: de::Error,
{
    let str: &str = Deserialize::deserialize(deserializer)?;
    parse_seconds(str).map_err(E::custom)
}
pub fn parse_seconds(input: &str) -> Result<Duration, ParseIntError> {
    let seconds = input.parse::<u64>()?;
    Ok(Duration::from_secs(seconds))
}
