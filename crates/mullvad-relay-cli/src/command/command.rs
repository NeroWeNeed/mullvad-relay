use std::{
    io::Write,
    path::{Path, PathBuf},
};

use chacha20::{ChaCha20, cipher::KeyIvInit};
use clap::{Args, Parser, Subcommand};
use mullvad_relay::config::ConfigError;
use sha3::{Digest, Sha3_256};

use crate::command::{generate::GenerateCommand, serve::ServeCommand};

#[derive(Debug, Parser)]
#[command(name = "mullvad-relay")]
#[clap(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

impl<T> CommandAction<T> for Cli {
    type Error = crate::error::Error;

    async fn handle(self, data: T) -> Result<(), Self::Error> {
        self.command.handle(data).await
    }
}
#[derive(Debug, Subcommand)]
pub enum Command {
    Serve(ServeCommand),
    Generate {
        #[command(subcommand)]
        command: GenerateCommand,
    },
}
impl<T> CommandAction<T> for Command {
    type Error = crate::error::Error;

    async fn handle(self, data: T) -> Result<(), Self::Error> {
        match self {
            Command::Serve(command) => command.handle(data).await,
            Command::Generate { command } => command.handle(data).await,
        }
    }
}

#[derive(Debug, Clone, Args, Default)]
#[group(required = false)]
pub struct EncryptionKey {
    #[arg(long)]
    key_file: Option<PathBuf>,
    #[arg(long)]
    key: Option<String>,
}
impl EncryptionKey {
    pub fn to_chacha20(self) -> Result<ChaCha20, ConfigError> {
        let mut buffer = Vec::new();
        self.write(&mut buffer)?;
        let key: [u8; 32] = buffer.try_into().unwrap();
        let nonce = [0u8; 12];
        Ok(ChaCha20::new(&key.into(), &nonce.into()))
    }
    pub fn write(self, output: &mut Vec<u8>) -> Result<(), std::io::Error> {
        let mut sha = Sha3_256::default();

        if let Some(key) = self.key {
            sha.write_all(key.as_bytes())?;
        } else if let Some(file) = self.key_file {
            sha.write_all(std::fs::read(file)?.as_slice())?;
        } else {
            match std::env::var_os("MULLVAD_RELAY_KEY_FILE") {
                Some(path) => {
                    sha.write_all(&std::fs::read(Path::new(&path))?)?;
                }
                None => {
                    sha.write_all(
                        std::env::var("MULLVAD_RELAY_KEY")
                            .map_err(|err| {
                                std::io::Error::new(
                                    std::io::ErrorKind::NotFound,
                                    format!("missing mullvad key: {err}"),
                                )
                            })?
                            .as_bytes(),
                    )?;
                }
            }
        }
        output.extend(sha.finalize());
        Ok(())
    }
}

pub trait CommandAction<D> {
    type Error;
    fn handle(self, data: D) -> impl Future<Output = Result<(), Self::Error>>;
}
