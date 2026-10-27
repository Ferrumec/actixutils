use ipnet::IpNet;
use std::net::IpAddr;

/// The set of reverse-proxy networks whose `X-Forwarded-For` header is trusted.
///
/// Used by [`ClientIpMiddleware`](crate::middleware::ClientIpMiddleware): the header is
/// honoured only when the direct peer falls inside one of these networks, so an arbitrary
/// client can't spoof its own address.
///
/// # Example
/// ```rust
/// use actixutils::locals::ProxyConfig;
///
/// let cfg = ProxyConfig::new(vec![
///     "10.0.0.0/8".parse().unwrap(),
///     "172.16.0.0/12".parse().unwrap(),
/// ]);
/// assert!(cfg.is_trusted("10.1.2.3".parse().unwrap()));
/// assert!(!cfg.is_trusted("203.0.113.9".parse().unwrap()));
/// ```
#[derive(Debug, Clone)]
pub struct ProxyConfig {
    trusted_proxies: Vec<IpNet>,
}

impl ProxyConfig {
    /// Create a config trusting every address inside the given networks.
    ///
    /// An empty list trusts no proxy, so the peer address is always used.
    pub fn new(trusted_proxies: Vec<IpNet>) -> Self {
        Self { trusted_proxies }
    }

    /// Returns `true` if `ip` falls inside any configured trusted network.
    pub fn is_trusted(&self, ip: IpAddr) -> bool {
        self.trusted_proxies
            .iter()
            .any(|network| network.contains(&ip))
    }
}
