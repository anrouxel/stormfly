use serde::{Deserialize, Serialize};
use std::{
    net::{IpAddr, Ipv4Addr},
    num::NonZeroU16,
    time::Duration,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Server {
    pub listen: IpAddr,
    pub port: NonZeroU16,
    #[serde(with = "humantime_serde")]
    pub grace: Duration,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            listen: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: NonZeroU16::new(3128).unwrap(),
            grace: Duration::from_secs(30),
        }
    }
}
