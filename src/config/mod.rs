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
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub use dns::Dns;
pub use pac::{Pac, PacBackend, PacMode};
pub use server::Server;

use crate::fl;

pub static PROJECT_DIRS: LazyLock<Option<ProjectDirs>> =
    LazyLock::new(|| ProjectDirs::from("eu", "anrouxel", "stormfly"));

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    pub server: Server,
    pub pac: Pac,
    pub dns: Dns,
}

impl Config {
    pub fn default_path() -> PathBuf {
        PROJECT_DIRS.as_ref().map_or_else(
            || PathBuf::from("config.toml"),
            |dirs| dirs.config_dir().join("config.toml"),
        )
    }

    pub fn init(path: &Path, force: bool) -> Result<()> {
        if path.exists() && !force {
            bail!(fl!("config-exists", path = path.to_string_lossy()));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(&Config::default())?;
        std::fs::write(path, content)
            .with_context(|| fl!("config-write-failed", path = path.to_string_lossy()))
    }

    pub fn load(path: &Path) -> Result<Self> {
        Figment::from(Serialized::defaults(Config::default()))
            .merge(Toml::file(path))
            .merge(Env::prefixed("STORMFLY_CONFIG_").split("__"))
            .extract()
            .with_context(|| fl!("config-invalid"))
    }

    pub fn validate(path: &Path) -> Result<()> {
        Figment::from(Serialized::defaults(Config::default()))
            .merge(Toml::file(path))
            .extract::<Config>()
            .map(drop)
            .with_context(|| fl!("config-invalid"))
    }
}
