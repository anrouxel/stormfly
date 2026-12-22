use anyhow::{Result, bail};
use rama::graceful::Scope;
use std::path::PathBuf;
use stormfly::{config::Config, fl, proxy};
use tracing::{debug, info};

pub async fn execute(config: Option<PathBuf>) -> Result<()> {
    let path = match config {
        Some(path) if !path.exists() => {
            bail!(fl!("config-file-not-found", path = path.to_string_lossy()))
        }
        Some(path) => path,
        None => Config::default_path(),
    };
    let config = Config::load(&path)?;

    debug!("{}", fl!("config-loaded", config = format!("{:?}", config)));

    let scope = Scope::new()
        .with_default_signal()
        .with_grace(config.server.grace);

    let addr = proxy::server(&scope, config).await?;
    info!("{}", fl!("proxy-running", addr = addr.to_string()));

    scope.join().await?;
    Ok(())
}
