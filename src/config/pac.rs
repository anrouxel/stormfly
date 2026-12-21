use rama::net::uri::Uri;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pac {
    pub mode: PacMode,
    pub backend: PacBackend,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum PacMode {
    #[default]
    Auto,
    Manual {
        url: Uri,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PacBackend {
    #[default]
    Native,
    Cranelift,
}
