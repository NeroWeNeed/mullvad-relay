use std::io::{Write, stdout};

use base64::Engine;
use chacha20::{ChaCha20, cipher::StreamCipher};
use clap::Args;
use mullvad_relay_commons::{Filtered, Protocol, parse_seconds};
use tokio_util::bytes::Buf;

use crate::{
    command::{CommandAction, EncryptionKey, generate::GenerateCommandParameters},
    error::GenerateError,
};

impl<T> CommandAction<T> for GenerateOpenVpnCommand {
    type Error = crate::error::Error;

    async fn handle(self, _: T) -> Result<(), Self::Error> {
        let mut encrypt: ChaCha20 = self.key.clone().to_chacha20()?;
        let request: mullvad_relay_api::model::relay::openvpn::Request = self.try_into()?;
        let output = serde_json::to_string(&request)?;
        let mut output_buffer = vec![0u8; output.len()];
        output.as_bytes().copy_to_slice(&mut output_buffer);
        encrypt.apply_keystream(output_buffer.as_mut_slice());
        stdout().write_all(
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .encode(&output_buffer)
                .as_bytes(),
        )?;
        Ok(())
    }
}

impl<'a> TryFrom<GenerateOpenVpnCommand> for mullvad_relay_api::model::relay::openvpn::Request<'a> {
    type Error = GenerateError;

    fn try_from(value: GenerateOpenVpnCommand) -> Result<Self, Self::Error> {
        Ok(Self {
            seed: value.parameters.seed.map(|value| value.into()),
            frequency: parse_seconds(&value.parameters.frequency)?,
            locations: match value.parameters.locations {
                Some(locations) => Some(Filtered::parse(locations)?),
                None => None,
            },
            owned: value.parameters.owned,
            providers: match value.parameters.providers {
                Some(providers) => Some(Filtered::new(providers)?),
                None => None,
            },
            ip_resolution: value.parameters.ip,
            port: value.parameters.port,
            protocol: value.protocol,
        })
    }
}
#[derive(Debug, Clone, Args)]
pub struct GenerateOpenVpnCommand {
    #[clap(flatten)]
    pub key: EncryptionKey,

    #[clap(flatten)]
    pub parameters: GenerateCommandParameters,

    #[arg(long)]
    pub protocol: Option<Protocol>,
}
