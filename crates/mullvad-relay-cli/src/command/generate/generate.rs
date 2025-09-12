use clap::{Args, Subcommand};
use mullvad_relay_commons::{Filter, PeerIpResolution};

use crate::command::{
    CommandAction,
    generate::{openvpn::GenerateOpenVpnCommand, wireguard::GenerateWireguardCommand},
};

#[derive(Debug, Subcommand)]
pub enum GenerateCommand {
    Wireguard(GenerateWireguardCommand),
    OpenVpn(GenerateOpenVpnCommand),
}
impl<T> CommandAction<T> for GenerateCommand {
    type Error = crate::error::Error;

    async fn handle(self, data: T) -> Result<(), Self::Error> {
        match self {
            Self::Wireguard(command) => command.handle(data).await,
            Self::OpenVpn(command) => command.handle(data).await,
        }
    }
}

#[derive(Debug, Clone, Args, Default)]
#[group(required = false, multiple = false)]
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
#[group(required = false, multiple = false)]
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
#[derive(Debug, Clone, Args)]
pub struct GenerateCommandParameters {
    #[arg(long)]
    pub seed: Option<String>,
    #[arg(long)]
    pub frequency: String,
    #[arg(long)]
    pub owned: Option<bool>,
    #[arg(long)]
    pub port: Option<u16>,
    #[arg(long)]
    pub ip: Option<PeerIpResolution>,
    #[clap(flatten)]
    pub locations: Option<FilterLocations>,
    #[clap(flatten)]
    pub providers: Option<FilterProviders>,
}
