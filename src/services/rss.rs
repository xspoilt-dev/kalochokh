use laravel::http::client;

use roxmltree::Node;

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
        .timeout(std::time::Duration::from_secs(18))
        .header(
            "accept",
            "application/rss+xml, application/atom+xml, application/xml, text/xml, */*",
        )
        .header("user-agent", "KalochokhNewsBot/1.0 (+https://kalochokh.com)")
        .await?;

    if !response.successful() {
        return Err(std::io::Error::other(format!("Feed responded with HTTP {}", response.status())).into());
    }

    let base = url::Url::parse(feed_url)?;
    Ok(parse_xml(&response.text(), Some(&base), limit)?)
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
    let image_selector = Selector::parse("img").unwrap();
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
            image_url: anchor
                .select(&image_selector)
                .next()
                .and_then(|img| img.attr("data-src").or_else(|| img.attr("src")))
                .and_then(|src| image_link(link.as_str(), src)),
        });
    }
    entries
}

pub fn image_link(base: &str, path: &str) -> Option<String> {
    let path = path.trim();
    if path.is_empty() {
        return None;
    }
    let url = url::Url::parse(base).ok()?.join(path).ok()?;
    (url.scheme() == "https" && url.username().is_empty() && url.password().is_none() && url.as_str().len() <= 500)
        .then(|| url.to_string())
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
    #[serde(default, rename = "imageUrl", alias = "image_url")]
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
    parse_xml(xml, None, limit).unwrap_or_default()
}

fn parse_xml(xml: &str, base: Option<&url::Url>, limit: usize) -> std::io::Result<Vec<FeedEntry>> {
    let xml = xml.trim_start_matches('\u{feff}').trim_start();
    let doc = roxmltree::Document::parse(xml).map_err(std::io::Error::other)?;
    if !matches!(doc.root_element().tag_name().name(), "rss" | "feed" | "RDF" | "channel") {
        return Err(std::io::Error::other("URL did not return RSS or Atom"));
    }
    Ok(doc
        .descendants()
        .filter(|n| matches!(n.tag_name().name(), "item" | "entry"))
        .filter_map(|item| parse_item(item, base))
        .take(limit)
        .collect())
}

fn resolve(node: Node<'_, '_>, base: Option<&url::Url>, value: &str) -> Option<String> {
    if value.trim().is_empty() {
        return None;
    }
    let mut base = base.cloned();
    let bases = node
        .ancestors()
        .filter_map(|n| n.attribute(("http://www.w3.org/XML/1998/namespace", "base")))
        .collect::<Vec<_>>();
    for part in bases.into_iter().rev() {
        base = url::Url::options().base_url(base.as_ref()).parse(part).ok();
    }
    let link = url::Url::options().base_url(base.as_ref()).parse(value.trim()).ok()?;
    (matches!(link.scheme(), "http" | "https") && link.username().is_empty() && link.password().is_none())
        .then(|| link.to_string())
}

fn markup(node: Node<'_, '_>) -> String {
    node.children()
        .map(|child| {
            if child.is_element() {
                &node.document().input_text()[child.range()]
            } else {
                child.text().unwrap_or("")
            }
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn parse_item(item: Node<'_, '_>, base: Option<&url::Url>) -> Option<FeedEntry> {
    let field = |name: &str| item.children().find(|n| n.tag_name().name() == name);
    let text = |name: &str| field(name).map(markup).filter(|s| !s.is_empty());
    let clean = |raw: String| {
        scraper::Html::parse_fragment(&raw)
            .root_element()
            .text()
            .collect::<String>()
            .trim()
            .to_owned()
    };
    let title = clean(text("title")?);
    if title.is_empty() {
        return None;
    }
    let link = item
        .children()
        .filter(|n| n.tag_name().name() == "link" && n.attribute("rel").unwrap_or("alternate") == "alternate")
        .find_map(|n| resolve(n, base, n.attribute("href").or_else(|| n.text())?))
        .or_else(|| {
            field("guid")
                .filter(|n| n.attribute("isPermaLink") != Some("false"))
                .and_then(|n| resolve(n, base, n.text().filter(|s| is_web_url(s))?))
        })?;
    let summary = text("description").or_else(|| text("summary")).unwrap_or_default();
    let full_text = text("encoded").or_else(|| {
        item.children()
            .find(|n| n.tag_name().name() == "content" && n.attribute("url").is_none() && n.attribute("src").is_none())
            .map(markup)
            .filter(|s| !s.is_empty())
    });
    let image_url = item
        .descendants()
        .filter(|n| {
            matches!(n.tag_name().name(), "content" | "thumbnail" | "enclosure")
                || n.attribute("rel") == Some("enclosure")
        })
        .filter(|n| {
            n.attribute("medium").is_none_or(|m| m == "image")
                && n.attribute("type").is_none_or(|t| t.starts_with("image/"))
        })
        .find_map(|n| resolve(n, base, n.attribute("url").or_else(|| n.attribute("href"))?))
        .or_else(|| {
            full_text.iter().chain(std::iter::once(&summary)).find_map(|raw| {
                let html = scraper::Html::parse_fragment(raw);
                html.select(&scraper::Selector::parse("img").unwrap())
                    .find_map(|img| image_link(&link, img.attr("data-src").or_else(|| img.attr("src"))?))
            })
        });
    let full_text = full_text.filter(|s| !clean(s.clone()).is_empty());
    Some(FeedEntry {
        title,
        link,
        summary: clean(summary),
        full_text,
        image_url,
    })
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
