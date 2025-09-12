use axum::{
    extract::{Query, State},
    response::Response,
};
use chacha20::cipher::StreamCipher;
use hyper::{StatusCode, body::Buf};
use mullvad_relay_api::api::relay::wireguard;

use crate::api::relay::chacha20;
use crate::{RelayState, api::relay::TokenRequest};

//#[tracing::instrument(ret)]
pub async fn handle(
    Query(params): Query<TokenRequest>,
    State(state): State<RelayState>,
) -> Result<Response, StatusCode> {
    let request = params.token;
    let mut output = vec![0u8; request.len()];
    request.as_bytes().copy_to_slice(&mut output);
    chacha20(state.key.as_ref().clone())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .apply_keystream(&mut output);
    let output = str::from_utf8(&output).unwrap();
    let output = serde_json::from_str(&output).unwrap();
    Ok(wireguard::handle(output, state.client.as_ref()).await?)
}
