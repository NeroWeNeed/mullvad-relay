use crate::{config::Config, state::RelayState};
use axum::{Router, routing::get};
use std::error::Error;
use tokio_util::sync::CancellationToken;
mod api;
pub mod config;
mod state;

pub async fn serve(config: Config, token: CancellationToken) -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let state = RelayState::new(config.key);
    let app = Router::new()
        .route("/api/relay/wireguard", get(api::relay::wireguard::handle))
        .route("/api/relay/openvpn", get(api::relay::openvpn::handle))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(config.socket).await?;
    Ok(axum::serve(listener, app)
        .with_graceful_shutdown(token.cancelled_owned())
        .await?)
}
