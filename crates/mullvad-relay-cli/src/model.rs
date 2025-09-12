use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
};

use clap::{Args, Parser, Subcommand};
use mullvad_relay::config::{Config, ConfigError};
use mullvad_relay_commons::{Filter, Filtered, PeerIpResolution, Protocol, parse_seconds};
use pasetors::{
    keys::{Generate, SymmetricKey},
    version4::V4,
};

use crate::error::GenerateError;

#[derive(Debug, Clone, Args, Default)]
#[group(required = true, multiple = false)]
pub struct FilterLocations {
    #[arg(long, short = 'l')]
    pub include_location: Vec<String>,
    #[arg(long, short = 'L')]
    pub exclude_location: Vec<String>,
}
impl Filter<String> for FilterLocations {
    fn whitelisted(&self) -> &[String] {
        &self.include_location
    }

    fn blacklisted(&self) -> &[String] {
        &self.exclude_location
    }
}

#[derive(Debug, Clone, Args, Default)]
#[group(required = true, multiple = false)]
pub struct FilterProviders {
    #[arg(long, short = 'p')]
    pub include_provider: Vec<String>,
    #[arg(long, short = 'P')]
    pub exclude_provider: Vec<String>,
}
impl Filter<String> for FilterProviders {
    fn whitelisted(&self) -> &[String] {
        &self.include_provider
    }

    fn blacklisted(&self) -> &[String] {
        &self.exclude_provider
    }
}
