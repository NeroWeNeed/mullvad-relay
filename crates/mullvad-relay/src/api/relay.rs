use axum::{
    extract::{Query, State},
    response::Response,
};
use hyper::StatusCode;
use mullvad_relay_api::model::RelayRequest;

use crate::RelayState;

//#[tracing::instrument(ret)]
pub async fn handle(
    Query(params): Query<RelayRequest<'static>>,
    State(state): State<RelayState>,
) -> Result<Response, StatusCode> {
    Ok(mullvad_relay_api::api::relay::handle(params, state.client.as_ref()).await?)
}
