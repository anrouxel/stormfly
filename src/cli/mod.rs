mod autostart_cmd;
mod config_cmd;
mod run_cmd;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use autostart_cmd::AutostartAction;
use config_cmd::ConfigAction;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(flatten)]
    pub verbosity: clap_verbosity_flag::Verbosity,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Run {
        #[arg(short, long, value_name = "FILE", env = "STORMFLY_CONFIG")]
        config: Option<PathBuf>,
    },
    Autostart {
        #[command(subcommand)]
        action: AutostartAction,
    },
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

impl Cli {
    pub async fn execute(self) -> Result<()> {
        match self.command {
            Command::Run { config } => run_cmd::execute(config).await,
            Command::Autostart { action } => autostart_cmd::execute(action),
            Command::Config { action } => config_cmd::execute(action),
        }
    }
}
