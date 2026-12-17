use std::net::IpAddr;

use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxy {
    #[env("KALOCHOKH_TRUSTED_PROXY")]
    trusted_ip: Option<String>,
}

impl Proxy {
    pub fn trusted_ip(&self) -> Option<IpAddr> {
        self.trusted_ip.as_deref()?.trim().parse().ok()
    }
}
