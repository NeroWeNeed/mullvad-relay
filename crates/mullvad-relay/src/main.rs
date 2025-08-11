use crate::{shutdown::shutdown_signal, state::RelayState};
use axum::{Router, routing::get};
use std::error::Error;
mod api;
mod shutdown;
mod state;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let state = RelayState::new();
    let app = Router::new()
        .route("/api/relay", get(api::relay::handle))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
