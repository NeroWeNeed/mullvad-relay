use clap::Parser;
use mullvad_relay::{config::Config, serve};
use tokio::signal;
use tokio_util::sync::CancellationToken;

use crate::command::Cli;

pub mod command;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        command::Command::Serve(inner) => {
            let config: Config = inner.try_into()?;
            let cancel = CancellationToken::new();
            let handle = tokio::spawn(shutdown_signal(cancel.clone()));
            serve(config, cancel).await?;
            handle.await?;
        }
        command::Command::Generate(inner) => {}
    }
    Ok(())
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
