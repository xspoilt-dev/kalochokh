use laravel::http::client;

use crate::support::slug::strip_html_tags;

#[derive(Debug, Clone)]
pub struct FeedEntry {
    pub title: String,
    pub link: String,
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
    #[derive(serde::Deserialize)]
    struct Entry {
        title: String,
        link: String,
    }
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Response {
        List(Vec<Entry>),
        Wrapped { items: Vec<Entry> },
        Data { data: Vec<Entry> },
    }
    let response = client::get(url).header("user-agent", "KalochokhNewsBot/1.0").await?;
    if !response.successful() {
        return Err(std::io::Error::other(format!("Feed responded with HTTP {}", response.status())).into());
    }
    let items = match response.json::<Response>()? {
        Response::List(items) | Response::Wrapped { items } => items,
        Response::Data { data } => data,
    };
    Ok(items
        .into_iter()
        .filter(|item| !item.title.trim().is_empty() && is_web_url(&item.link))
        .take(limit)
        .map(|item| FeedEntry {
            title: item.title,
            link: item.link,
            summary: String::new(),
            image_url: None,
        })
        .collect())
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
