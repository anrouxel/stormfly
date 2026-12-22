use std::path::PathBuf;

use anyhow::{Result, bail};
use clap::{Args, Subcommand};
use stormfly::{config::Config, fl};

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    Init {
        #[command(flatten)]
        target: ConfigTarget,
        #[arg(short, long)]
        force: bool,
    },
    Validate {
        #[command(flatten)]
        target: ConfigTarget,
    },
}

#[derive(Debug, Args)]
pub struct ConfigTarget {
    #[arg(value_name = "FILE", env = "STORMFLY_CONFIG")]
    file: Option<PathBuf>,
}

pub fn execute(action: ConfigAction) -> Result<()> {
    match action {
        ConfigAction::Init { target, force } => {
            let path = target.file.unwrap_or_else(Config::default_path);
            Config::init(&path, force)?;
            println!("{}", fl!("config-init", path = path.to_string_lossy()));
        }
        ConfigAction::Validate { target } => {
            let path = match target.file {
                Some(path) if !path.exists() => {
                    bail!(fl!("config-file-not-found", path = path.to_string_lossy()))
                }
                Some(path) => path,
                None => Config::default_path(),
            };
            Config::validate(&path)?;
            println!("{}", fl!("config-validate"));
        }
    }
    Ok(())
}
