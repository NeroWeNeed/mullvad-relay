use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
};

use clap::Args;
use mullvad_relay::{
    config::{Config, ConfigError},
    serve,
};
use tokio::signal;
use tokio_util::sync::CancellationToken;

use crate::command::{CommandAction, EncryptionKey};

#[derive(Debug, Clone, Args)]
pub struct ServeCommand {
    #[clap(flatten)]
    host: Option<Host>,
    #[clap(flatten)]
    key: Option<EncryptionKey>,
}
impl<T> CommandAction<T> for ServeCommand {
    type Error = crate::error::Error;

    async fn handle(self, _: T) -> Result<(), Self::Error> {
        let config: Config = self.try_into()?;
        let cancel = CancellationToken::new();
        let handle = tokio::spawn(shutdown_signal(cancel.clone()));
        serve(config, cancel).await?;
        handle.await?;
        Ok(())
    }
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
            key: if let Some(key) = value.key {
                Some(Arc::new(key.to_chacha20()?))
            } else {
                None
            },
        })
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

pub async fn shutdown_signal(token: CancellationToken) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => { token.cancel(); },
        _ = terminate => { token.cancel(); },
    }
}
