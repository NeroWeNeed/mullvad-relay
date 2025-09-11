use axum::{
    extract::{Query, State},
    response::Response,
};
use hyper::StatusCode;
use mullvad_relay_api::{api::relay::wireguard, model::relay::wireguard::Request};

use crate::RelayState;

//#[tracing::instrument(ret)]
pub async fn handle(
    Query(params): Query<Request<'static>>,
    State(state): State<RelayState>,
) -> Result<Response, StatusCode> {
    Ok(wireguard::handle(params, state.client.as_ref()).await?)
}
