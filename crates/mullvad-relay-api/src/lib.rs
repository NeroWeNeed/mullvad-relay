pub mod mullvad {
    use std::collections::HashMap;

    pub mod client {
        pub use mullvad_client::*;
    }
    pub type LocationMap = HashMap<String, crate::mullvad::client::models::Location>;
}

pub mod api;
pub mod error;
pub mod model;

