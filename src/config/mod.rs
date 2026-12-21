mod dns;
mod pac;
mod server;

use anyhow::{Context, Result, bail};
use directories::ProjectDirs;
use figment::{
    Figment,
    providers::{Env, Format, Serialized, Toml},
};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::LazyLock};

pub use dns::Dns;
pub use pac::{Pac, PacBackend, PacMode};
pub use server::Server;
use tracing::instrument;

use crate::fl;

pub static PROJECT_DIRS: LazyLock<Option<ProjectDirs>> =
    LazyLock::new(|| ProjectDirs::from("eu", "anrouxel", "stormfly"));

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    pub server: Server,
    #[serde(flatten)]
    pub pac: Pac,
    pub dns: Dns,
}

impl Config {
    #[instrument(err)]
    pub fn load(path: Option<PathBuf>) -> Result<Self> {
        let mut figment = Figment::from(Serialized::defaults(Config::default()));
        if let Some(dirs) = PROJECT_DIRS.as_ref() {
            figment = figment.merge(Toml::file(dirs.config_dir().join("config.toml")));
        }
        if let Some(path) = path {
            if !path.is_file() {
                bail!(fl!("config-file-not-found", path = path.to_str()));
            }
            figment = figment.merge(Toml::file(path));
        }
        figment
            .merge(Env::prefixed("STORMFLY_").split("__"))
            .extract()
            .with_context(|| fl!("config-invalid"))
    }
}
