use std::{sync::Arc, time::Duration};

use hyper_tls::HttpsConnector;
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioTimer},
};
use mullvad_client::apis::{DefaultApiClient, configuration::Configuration};
use pasetors::{keys::SymmetricKey, version4::V4};

pub type RelayState = AppState<DefaultApiClient<HttpsConnector<HttpConnector>>>;

pub struct AppState<Client> {
    pub client: Arc<Client>,
    pub key: SymmetricKey<V4>,
}
impl AppState<DefaultApiClient<HttpsConnector<HttpConnector>>> {
    pub fn new(key: SymmetricKey<V4>) -> Self {
        let mut configuration = Configuration::with_client(
            Client::builder(TokioExecutor::new())
                .pool_timer(TokioTimer::new())
                .pool_idle_timeout(Duration::from_secs(30))
                .build::<_, String>(HttpsConnector::new()),
        );
        configuration.base_path = "https://api.mullvad.net/app".into();
        let client = DefaultApiClient::new(Arc::new(configuration));
        AppState {
            client: Arc::new(client),
            key,
        }
    }
}
impl<Client> Clone for AppState<Client> {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            key: self.key.clone(),
        }
    }
}
