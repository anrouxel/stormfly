use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dns {
    #[serde(with = "humantime_serde")]
    pub positive_max_ttl: Option<Duration>,
    #[serde(with = "humantime_serde")]
    pub positive_min_ttl: Option<Duration>,
    #[serde(with = "humantime_serde")]
    pub negative_max_ttl: Option<Duration>,
    #[serde(with = "humantime_serde")]
    pub negative_min_ttl: Option<Duration>,
}

impl Default for Dns {
    fn default() -> Self {
        Self {
            positive_max_ttl: Some(Duration::from_secs(60)),
            positive_min_ttl: None,
            negative_max_ttl: Some(Duration::from_secs(10)),
            negative_min_ttl: Some(Duration::from_secs(10)),
        }
    }
}
