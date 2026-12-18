use std::net::IpAddr;

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("Source unavailable")]
    Unavailable,
    #[error("Source response too large")]
    TooLarge,
    #[error("Source timed out")]
    Timeout,
}
use DownloadError::*;

fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            !v.is_private()
                && !v.is_loopback()
                && !v.is_link_local()
                && !v.is_documentation()
                && !matches!(
                    v.octets(),
                    [0 | 224..=255, ..] | [100, 64..=127, ..] | [192, 0, 0, _] | [198, 18..=19, ..]
                )
        }
        IpAddr::V6(v) => {
            matches!(v.segments()[0], 0x2000..=0x3fff) && !matches!(v.segments(), [0x2001, 0xdb8, ..] | [0x2002, ..])
        }
    }
}

pub async fn download(src: &str, limit: usize) -> Result<(url::Url, Vec<u8>), DownloadError> {
    tokio::time::timeout(std::time::Duration::from_secs(15), fetch(src, limit))
        .await
        .map_err(|_| Timeout)?
}

async fn fetch(src: &str, limit: usize) -> Result<(url::Url, Vec<u8>), DownloadError> {
    let mut url = url::Url::parse(src).map_err(|_| Unavailable)?;
    for _ in 0..5 {
        let host = url.domain().ok_or(Unavailable)?;
        if url.scheme() != "https" || url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
            return Err(Unavailable);
        }
        // Pin the checked address so DNS changes and redirects cannot reach private hosts.
        let addr = tokio::net::lookup_host((host, 443))
            .await
            .map_err(|_| Unavailable)?
            .filter(|a| public_ip(a.ip()))
            .min_by_key(|a| a.is_ipv6())
            .ok_or(Unavailable)?;
        let client = reqwest::Client::builder()
            .no_proxy()
            .resolve(host, addr)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| Unavailable)?;
        let mut response = client
            .get(url.clone())
            .header("user-agent", "KalochokhNewsBot/1.0")
            .send()
            .await
            .map_err(|_| Unavailable)?;
        if response.status().is_redirection() {
            let target = response
                .headers()
                .get("location")
                .ok_or(Unavailable)?
                .to_str()
                .map_err(|_| Unavailable)?;
            url = url.join(target).map_err(|_| Unavailable)?;
            continue;
        }
        if !response.status().is_success() {
            return Err(Unavailable);
        }
        if response.content_length().is_some_and(|n| n > limit as u64) {
            return Err(TooLarge);
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| Unavailable)? {
            if bytes.len() + chunk.len() > limit {
                return Err(TooLarge);
            }
            bytes.extend_from_slice(&chunk);
        }
        return Ok((url, bytes));
    }
    Err(Unavailable)
}
