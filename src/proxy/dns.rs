use rama::dns::client::{HickoryDnsResolver, hickory::resolver::config::ResolverOpts};

use crate::config::Dns;


pub fn build_dns_resolver(config: &Dns) -> HickoryDnsResolver {
    let mut dns_options = ResolverOpts::default();
    dns_options.positive_max_ttl = config.positive_max_ttl;
    dns_options.positive_min_ttl = config.positive_min_ttl;
    dns_options.negative_min_ttl = config.negative_min_ttl;
    dns_options.negative_max_ttl = config.negative_max_ttl;
    return HickoryDnsResolver::try_new_system_with_options(dns_options).unwrap();
}
