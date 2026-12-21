use std::{net::{IpAddr, Ipv4Addr}, num::NonZeroU16};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Server {
    pub listen: IpAddr,
    pub port: NonZeroU16,
    pub grace_secs: u64,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            listen: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: NonZeroU16::new(8080).unwrap(),
            grace_secs: 30,
        }
    }
}
