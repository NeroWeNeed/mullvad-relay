use crate::command::{Cli, CommandAction};
use clap::Parser;
pub mod command;
pub mod error;

#[tokio::main]
async fn main() -> Result<(), error::Error> {
    let cli = Cli::parse();
    cli.handle(()).await
}
