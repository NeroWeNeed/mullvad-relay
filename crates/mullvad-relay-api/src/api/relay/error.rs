use hyper::StatusCode;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("missing relay endpoint")]
    MissingEndpoint,
    #[error("missing relay public key")]
    MissingPublicKey,
    #[error(transparent)]
    Rng(#[from] rand::distr::uniform::Error),
}

impl From<Error> for StatusCode {
    fn from(value: Error) -> Self {
        match value {
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
