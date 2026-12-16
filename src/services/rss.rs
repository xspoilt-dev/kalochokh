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
