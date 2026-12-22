use std::path::PathBuf;

use anyhow::{Ok, Result};
use clap::Parser;
use rama::graceful::Scope;
use stormfly::{config::Config, fl, i18n, proxy};
use tracing::{debug, info};

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,

    #[arg(short, long, value_name = "FILE", env = "STORMFLY_CONFIG")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();

    i18n::init_i18n();

    let config = Config::load(cli.config).unwrap();

    debug!("{}", fl!("config-loaded", config = format!("{:?}", config)));

    let scope = Scope::new()
        .with_default_signal()
        .with_grace(config.server.grace);

    let addr = proxy::server(&scope, config).await.unwrap();
    info!("{}", fl!("proxy-running", addr = addr.to_string()));

    scope.join().await.unwrap();
    Ok(())
}
