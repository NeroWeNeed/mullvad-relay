use axum::{
    extract::{Query, State},
    response::Response,
};
use hyper::StatusCode;
use mullvad_relay_api::{api::relay::openvpn, model::relay::openvpn::Request};

use crate::RelayState;

//#[tracing::instrument(ret)]
pub async fn handle(
    Query(params): Query<Request<'static>>,
    State(state): State<RelayState>,
) -> Result<Response, StatusCode> {
    Ok(openvpn::handle(params, state.client.as_ref()).await?)
}
