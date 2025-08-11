use std::{sync::Arc, time::Duration};

use hyper_tls::HttpsConnector;
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioTimer},
};
use mullvad_client::apis::{DefaultApiClient, configuration::Configuration};

pub type RelayState = AppState<DefaultApiClient<HttpsConnector<HttpConnector>>>;

pub struct AppState<Client> {
    pub client: Arc<Client>,
}
impl AppState<DefaultApiClient<HttpsConnector<HttpConnector>>> {
    pub fn new() -> Self {
        let mut configuration = Configuration::with_client(
            Client::builder(TokioExecutor::new())
                .pool_timer(TokioTimer::new())
                .pool_idle_timeout(Duration::from_secs(30))
                .http2_only(true)
                .build::<_, String>(HttpsConnector::new()),
        );
        configuration.base_path = "https://api.mullvad.net/app".into();
        let client = DefaultApiClient::new(Arc::new(configuration));
        AppState {
            client: Arc::new(client),
        }
    }
}
impl<Client> Clone for AppState<Client> {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
        }
    }
}
