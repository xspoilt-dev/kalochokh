use laravel::http::client;

use crate::support::slug::strip_html_tags;

#[derive(Debug, Clone)]
pub struct FeedEntry {
    pub title: String,
    pub link: String,
    pub full_text: Option<String>,
    pub summary: String,
    pub image_url: Option<String>,
}

pub async fn fetch_rss_entries(feed_url: &str, limit: usize) -> laravel::Result<Vec<FeedEntry>> {
    let response = client::get(feed_url)
        .header("user-agent", "KalochokhNewsBot/1.0 (+https://kalochokh.com)")
        .await?;

    if !response.successful() {
        return Err(std::io::Error::other(format!("Feed responded with HTTP {}", response.status())).into());
    }

    Ok(parse_feed_xml(&response.text(), limit))
}

pub async fn fetch_web_entries(page_url: &str, limit: usize) -> laravel::Result<Vec<FeedEntry>> {
    let base = url::Url::parse(page_url)?;
    if base.scheme() != "https" || base.host_str().is_none() {
        return Err(std::io::Error::other("Web sources require a public HTTPS URL").into());
    }
    let response = client::get(page_url)
        .header("user-agent", "KalochokhNewsBot/1.0")
        .await?;
    if !response.successful() {
        return Err(std::io::Error::other(format!("Page responded with HTTP {}", response.status())).into());
    }
    Ok(parse_heading_links(&base, &response.text(), limit))
}

pub fn parse_heading_links(base: &url::Url, html: &str, limit: usize) -> Vec<FeedEntry> {
    use scraper::{Html, Selector};
    use std::collections::HashSet;

    let document = Html::parse_document(html);
    let selector = Selector::parse("h2 a[href], h3 a[href], a[href]:has(h2), a[href]:has(h3)").unwrap();
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for anchor in document.select(&selector) {
        if entries.len() >= limit {
            break;
        }
        let Some(href) = anchor.value().attr("href") else {
            continue;
        };
        let Ok(mut link) = base.join(href) else { continue };
        if link.origin() != base.origin() {
            continue;
        }
        link.set_fragment(None);
        let title = anchor
            .text()
            .collect::<Vec<_>>()
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if title.is_empty() || title.len() > 255 || link.path() == base.path() || !seen.insert(link.to_string()) {
            continue;
        }
        entries.push(FeedEntry {
            title,
            link: link.to_string(),
            full_text: None,
            summary: String::new(),
            image_url: None,
        });
    }
    entries
}

pub fn is_web_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub async fn fetch_api_entries(url: &str, limit: usize) -> laravel::Result<Vec<FeedEntry>> {
    let endpoint = api_endpoint(url)?;
    let paginate = endpoint.host_str() == Some("news-api-v2.vercel.app")
        && endpoint.path() == "/api/news"
        && !endpoint.query_pairs().any(|(key, _)| key == "limit" || key == "offset");
    let mut entries = Vec::new();
    let mut offset = 0;
    let mut seen = std::collections::HashSet::new();
    loop {
        if paginate {
            let mut page = endpoint.clone();
            page.query_pairs_mut()
                .append_pair("limit", "500")
                .append_pair("offset", &offset.to_string());
            let (items, total) = fetch_api_page(page.as_str()).await?;
            let received = items.len();
            for item in items {
                if is_web_url(&item.link) && !item.title.trim().is_empty() && seen.insert(item.link.clone()) {
                    entries.push(item.into_feed());
                }
            }
            offset += received;
            if entries.len() >= limit || received == 0 || total.is_none_or(|total| offset >= total) {
                break;
            }
        } else {
            let (items, _) = fetch_api_page(endpoint.as_str()).await?;
            entries.extend(
                items
                    .into_iter()
                    .filter(|item| is_web_url(&item.link) && !item.title.trim().is_empty())
                    .map(ApiEntry::into_feed),
            );
            break;
        }
    }
    entries.truncate(limit);
    Ok(entries)
}

#[derive(serde::Deserialize)]
struct ApiEntry {
    title: String,
    link: String,
    #[serde(default)]
    description: Option<String>,
    text: Option<serde_json::Value>,
    content: Option<serde_json::Value>,
    #[serde(default, rename = "imageUrl")]
    image_url: Option<String>,
}

impl ApiEntry {
    fn into_feed(self) -> FeedEntry {
        FeedEntry {
            title: self.title,
            link: self.link,
            full_text: [self.text, self.content]
                .into_iter()
                .flatten()
                .find_map(|value| value.as_str().filter(|s| !s.trim().is_empty()).map(str::to_owned)),
            summary: self.description.unwrap_or_default(),
            image_url: self.image_url,
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum ApiResponse {
    List(Vec<ApiEntry>),
    Items { items: Vec<ApiEntry> },
    Data { data: Vec<ApiEntry>, total: Option<usize> },
    Sections { data: Vec<ApiSection> },
}

#[derive(serde::Deserialize)]
struct ApiSection {
    articles: Vec<ApiEntry>,
}

async fn fetch_api_page(url: &str) -> laravel::Result<(Vec<ApiEntry>, Option<usize>)> {
    let response = client::get(url)
        .header("user-agent", "KalochokhNewsBot/1.0")
        .header("accept", "application/json")
        .await?;
    if !response.successful() {
        return Err(std::io::Error::other(format!("API responded with HTTP {}", response.status())).into());
    }
    let body: serde_json::Value = response
        .json()
        .map_err(|_| std::io::Error::other("API returned non-JSON content. Enter the JSON endpoint URL."))?;
    if body.get("success").and_then(|value| value.as_bool()) == Some(false) {
        return Err(std::io::Error::other("API reported a failure. Check the source endpoint.").into());
    }
    match serde_json::from_value::<ApiResponse>(body)? {
        ApiResponse::List(items) | ApiResponse::Items { items } => Ok((items, None)),
        ApiResponse::Data { data, total } => Ok((data, total)),
        ApiResponse::Sections { data } => Ok((data.into_iter().flat_map(|section| section.articles).collect(), None)),
    }
}

fn api_endpoint(url: &str) -> laravel::Result<url::Url> {
    let mut endpoint = url::Url::parse(url)?;
    if endpoint.scheme() == "https" && endpoint.host_str() == Some("news-api-v2.vercel.app") && endpoint.path() == "/" {
        endpoint.set_path("/api/news");
    }
    Ok(endpoint)
}

pub fn parse_feed_xml(xml: &str, limit: usize) -> Vec<FeedEntry> {
    let mut entries = Vec::new();
    let tag = if xml.contains("<item") { "item" } else { "entry" };
    let open_tag = format!("<{tag}");
    let close_tag = format!("</{tag}>");

    let mut rest = xml;
    while let Some(start) = rest.find(&open_tag) {
        rest = &rest[start..];
        let Some(end) = rest.find(&close_tag) else {
            break;
        };
        let block = &rest[..end + close_tag.len()];
        rest = &rest[end + close_tag.len()..];

        let title = extract_tag(block, "title").unwrap_or_default();
        let link = extract_link(block).unwrap_or_default();
        let summary = extract_tag(block, "description")
            .or_else(|| extract_tag(block, "summary"))
            .unwrap_or_default();
        let image_url = extract_attr(block, "media:content", "url").or_else(|| extract_attr(block, "enclosure", "url"));

        if !title.is_empty() && !link.is_empty() {
            entries.push(FeedEntry {
                title: decode_xml_entities(&strip_html_tags(&title)),
                link: link.trim().to_string(),
                full_text: extract_tag(block, "content:encoded").or_else(|| extract_tag(block, "content")),
                summary: decode_xml_entities(&strip_html_tags(&summary)),
                image_url,
            });
        }

        if entries.len() >= limit {
            break;
        }
    }

    entries
}

fn extract_tag(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let start = block.find(&open)?;
    let after_open = &block[start + open.len()..];
    let gt = after_open.find('>')?;
    let inner_start = &after_open[gt + 1..];
    let end = inner_start.find(&close)?;
    let raw = inner_start[..end].trim();

    let cleaned = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw);

    Some(cleaned.trim().to_string())
}

fn extract_link(block: &str) -> Option<String> {
    if let Some(text_link) = extract_tag(block, "link")
        && !text_link.is_empty()
    {
        return Some(text_link);
    }
    extract_attr(block, "link", "href")
}

fn extract_attr(block: &str, tag: &str, attr: &str) -> Option<String> {
    let marker = format!("<{tag}");
    let start = block.find(&marker)?;
    let fragment = &block[start..];
    let end = fragment.find('>')?;
    let tag_slice = &fragment[..end];
    let needle = format!("{attr}=\"");
    let attr_start = tag_slice.find(&needle)? + needle.len();
    let rest = &tag_slice[attr_start..];
    let attr_end = rest.find('"')?;
    Some(rest[..attr_end].to_string())
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod tests {
    use super::parse_feed_xml;

    #[test]
    fn parses_rss_items() {
        let xml = r#"
        <rss><channel>
            <item>
                <title><![CDATA[বাংলাদেশ টেক আপডেট]]></title>
                <link>https://example.com/news/1</link>
                <description><![CDATA[<p>নতুন উদ্যোগ</p>]]></description>
                <enclosure url="https://example.com/img.jpg" type="image/jpeg" />
            </item>
        </channel></rss>"#;

        let items = parse_feed_xml(xml, 5);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "বাংলাদেশ টেক আপডেট");
        assert_eq!(items[0].link, "https://example.com/news/1");
        assert_eq!(items[0].summary, "নতুন উদ্যোগ");
        assert_eq!(items[0].image_url.as_deref(), Some("https://example.com/img.jpg"));
    }
}

#[cfg(test)]
mod heading_tests {
    use super::parse_heading_links;

    #[test]
    fn extracts_unique_same_origin_heading_links() {
        let base = url::Url::parse("https://example.org/news").unwrap();
        let html = r#"<h2><a href="/story/1#top">First story</a></h2>
            <a href="/story/1"><h3>Duplicate</h3></a>
            <h3><a href="https://other.org/story">External</a></h3>
            <a href="/story/2"><h2>Second story</h2></a>"#;
        let entries = parse_heading_links(&base, html, 5);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].link, "https://example.org/story/1");
        assert_eq!(entries[1].title, "Second story");
    }
}
