use std::path::PathBuf;

use clap::Parser;
use tracing::info;

use crate::config::Config;

mod config;
mod i18n;
mod proxy;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,

    #[arg(short, long, value_name = "FILE", env = "STORMFLY_CONFIG")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();

    i18n::init_i18n();

    let config = Config::load(cli.config).expect("failed to load config");

    info!("{}", fl!("hello-world"));

    proxy::run(config).await;
}
