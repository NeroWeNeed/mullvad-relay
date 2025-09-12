use std::{sync::Arc, time::Duration};

use hyper_tls::HttpsConnector;
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioTimer},
};
use mullvad_client::apis::{DefaultApiClient, configuration::Configuration};

pub type RelayState = AppState<DefaultApiClient<HttpsConnector<HttpConnector>>, Vec<u8>>;

pub struct AppState<Client, Key> {
    pub client: Arc<Client>,
    pub key: Arc<Key>,
}
impl<Key> AppState<DefaultApiClient<HttpsConnector<HttpConnector>>, Key> {
    pub fn new(key: Key) -> Self {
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
            key: Arc::new(key),
        }
    }
}
impl<Client, Key> Clone for AppState<Client, Key> {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            key: self.key.clone(),
        }
    }
}
