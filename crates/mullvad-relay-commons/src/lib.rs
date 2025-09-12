use std::{fmt::Display, ops::Index, str::FromStr};

use serde::{Deserialize, Serialize, de};

mod filter;
mod from_seconds;
pub use filter::*;
pub use from_seconds::*;
#[cfg_attr(
    feature = "clap",
    derive(Debug, Clone, Copy, Serialize, Deserialize, Default, clap::ValueEnum)
)]
#[cfg_attr(
    not(feature = "clap"),
    derive(Debug, Clone, Copy, Serialize, Deserialize, Default)
)]
#[serde(rename_all = "kebab-case")]
pub enum PeerIpResolution {
    #[default]
    PreferIpv6,
    RequireIpv4,
    PreferIpv4,
    RequireIpv6,
}
#[cfg_attr(
    feature = "clap",
    derive(Debug, Clone, Copy, Serialize, Deserialize, clap::ValueEnum)
)]
#[cfg_attr(
    not(feature = "clap"),
    derive(Debug, Clone, Copy, Serialize, Deserialize)
)]
#[serde(rename_all = "kebab-case")]
pub enum Protocol {
    Udp,
    Tcp,
}

#[derive(Debug, Clone, Copy)]
pub enum Location {
    Country(LocationBuffer<2>),
    CountryAndCity(LocationBuffer<5>),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocationBuffer<const N: usize>([u8; N]);
impl<const N: usize> Index<usize> for LocationBuffer<N> {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        self.0.index(index)
    }
}
impl Location {
    pub fn country(&self) -> &str {
        match self {
            Location::Country(value) => str::from_utf8(&value.0).unwrap(),
            Location::CountryAndCity(value) => str::from_utf8(&value.0).unwrap(),
        }
    }
    pub fn city(&self) -> Option<&str> {
        match self {
            Location::Country(_) => None,
            Location::CountryAndCity(value) => Some(str::from_utf8(&value.0[2..]).unwrap()),
        }
    }
    pub fn matches(&self, other: &Location) -> bool {
        match self {
            Location::Country(buffer) => match other {
                Location::Country(other) => buffer == other,
                Location::CountryAndCity(other) => buffer.0 == other.0[0..2],
            },
            Location::CountryAndCity(buffer) => match other {
                Location::Country(_) => false,
                Location::CountryAndCity(other) => buffer == other,
            },
        }
    }
}
impl Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Location::Country(value) => {
                f.write_fmt(format_args!("{}", str::from_utf8(&value.0).unwrap()))
            }
            Location::CountryAndCity(value) => f.write_fmt(format_args!(
                "{}-{}",
                str::from_utf8(&value.0[0..2]).unwrap(),
                str::from_utf8(&value.0[2..]).unwrap()
            )),
        }
    }
}
#[derive(Debug)]
pub struct InvalidLocation(String);
impl Display for InvalidLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("invalid location: {}", self.0))
    }
}
impl FromStr for Location {
    type Err = InvalidLocation;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buffer = s.as_bytes();
        match s.len() {
            2 => Ok(Location::Country(LocationBuffer([buffer[0], buffer[1]]))),
            6 => Ok(Location::CountryAndCity(LocationBuffer([
                buffer[0], buffer[1], buffer[3], buffer[4], buffer[5],
            ]))),
            _ => return Err(InvalidLocation(s.into())),
        }
    }
}

impl<'de> Deserialize<'de> for Location {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Location::from_str(&value).map_err(|err| de::Error::custom(err))
    }
}
impl Serialize for Location {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Location::Country(value) => serializer.serialize_str(str::from_utf8(&value.0).unwrap()),
            Location::CountryAndCity(value) => serializer.serialize_str(
                format!(
                    "{}-{}",
                    str::from_utf8(&value.0[0..2]).unwrap(),
                    str::from_utf8(&value.0[2..5]).unwrap(),
                )
                .as_str(),
            ),
        }
    }
}
