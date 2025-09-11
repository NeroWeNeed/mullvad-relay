use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
};

use clap::{ArgGroup, Args, Parser, Subcommand};
use mullvad_relay::config::{Config, ConfigError};
use mullvad_relay_api::model::{Filter, LocationFilter, PeerIpResolution};
use pasetors::{
    keys::{Generate, SymmetricKey},
    version4::V4,
};

#[derive(Debug, Parser)]
#[command(name = "mullvad-relay")]
#[clap(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}
#[derive(Debug, Subcommand)]
pub enum Command {
    Serve(ServeCommand),
    Generate(GenerateCommand),
}

#[derive(Debug, Clone, Args)]
#[group(required = false)]
pub struct Key {
    #[arg(long)]
    key_file: Option<PathBuf>,
    #[arg(long)]
    key: Option<String>,
}
impl TryFrom<Key> for SymmetricKey<V4> {
    type Error = ConfigError;

    fn try_from(value: Key) -> Result<Self, Self::Error> {
        if let Some(key) = value.key {
            Ok(SymmetricKey::from(key.as_bytes())?)
        } else if let Some(file) = value.key_file {
            Ok(SymmetricKey::from(&std::fs::read(file)?)?)
        } else {
            Ok(SymmetricKey::generate()?)
        }
    }
}

#[derive(Debug, Clone, Args, Default)]
#[group(required = false, multiple = true)]
pub struct Host {
    #[arg(long, conflicts_with = "address")]
    host: Option<IpAddr>,
    #[arg(long, conflicts_with = "address")]
    port: Option<u16>,
    #[arg(long, exclusive = true)]
    address: Option<String>,
}
impl TryFrom<Host> for SocketAddr {
    type Error = ConfigError;

    fn try_from(value: Host) -> Result<Self, Self::Error> {
        if let Some(address) = value.address {
            Ok(address.parse::<SocketAddr>()?)
        } else {
            Ok(SocketAddr::new(
                value.host.unwrap_or(DEFAULT_HOST),
                value.port.unwrap_or(DEFAULT_PORT),
            ))
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct ServeCommand {
    #[clap(flatten)]
    host: Option<Host>,
    #[clap(flatten)]
    key: Option<Key>,
}
const DEFAULT_HOST: IpAddr = IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0));
const DEFAULT_PORT: u16 = 3000;
impl TryFrom<ServeCommand> for Config {
    type Error = ConfigError;

    fn try_from(value: ServeCommand) -> Result<Self, Self::Error> {
        Ok(Self {
            socket: value.host.map_or_else(
                || Ok(SocketAddr::new(DEFAULT_HOST, DEFAULT_PORT)),
                |value| value.try_into(),
            )?,
            key: value.key.map_or_else(
                || SymmetricKey::generate().map_err(|err| err.into()),
                |key| key.try_into(),
            )?,
        })
    }
}

#[derive(Debug, Clone, Args)]
pub struct GenerateCommand {
    #[clap(flatten)]
    pub key: Key,
    #[arg(long)]
    pub seed: String,
    #[arg(long)]
    pub frequency: String,
    #[arg(long)]
    pub owned: Option<bool>,
    #[arg(long)]
    pub daita: Option<bool>,
    #[arg(long)]
    pub port: Option<u16>,
    //    #[clap(long, default_value_t, value_enum)]
    //    pub ip_resolution: Option<PeerIpResolution>,
    //  pub locations: Option<Filter<Vec<LocationFilter<'a>>>>,
    // pub providers: Option<Filter<Vec<String>>>,
}
