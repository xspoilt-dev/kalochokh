use laravel::http::Response;

use crate::models::{Article, ArticleStatus};

pub async fn rss() -> laravel::Result<Response> {
    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    let articles = Article::query()
        .filter(Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true))
        .order_by(Article::published_at.desc())
        .limit(30)
        .get()
        .await?;

    let mut items_xml = String::new();
    for article in articles {
        let url = format!("{base}/news/{}/{}", article.id, article.slug);
        let title = escape_xml(&article.title);
        let summary = escape_xml(&article.summary);
        items_xml.push_str(&format!(
            "<item><title>{title}</title><link>{url}</link><guid>{url}</guid><description>{summary}</description></item>"
        ));
    }

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\"><channel><title>কালোচোখ (Kalochokh)</title><link>{base}</link><description>সত্যের পাশে, সবসময়</description><language>bn</language>{items_xml}</channel></rss>"
    );

    Ok(Response::new(xml).with_header("content-type", "application/rss+xml; charset=utf-8"))
}

pub async fn sitemap() -> laravel::Result<Response> {
    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    let articles = Article::query()
        .filter(Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true))
        .order_by(Article::published_at.desc())
        .limit(500)
        .get()
        .await?;

    let mut urls_xml = format!("<url><loc>{base}/</loc><changefreq>always</changefreq></url>");
    for article in articles {
        let url = format!("{base}/news/{}/{}", article.id, article.slug);
        urls_xml.push_str(&format!("<url><loc>{url}</loc></url>"));
    }

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{urls_xml}</urlset>"
    );

    Ok(Response::new(xml).with_header("content-type", "application/xml; charset=utf-8"))
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
