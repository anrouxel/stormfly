mod cli;

use anyhow::Result;
use clap::Parser;
use stormfly::i18n;

use crate::cli::Cli;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();

    i18n::init_i18n();

    cli.execute().await
}
