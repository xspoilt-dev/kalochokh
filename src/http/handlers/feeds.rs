use laravel::db;
use laravel::http::Response;
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::models::{Article, ArticleStatus, Category, SiteSetting};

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
        let url = escape_xml(&article_url(base, article.id, &article.slug));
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

fn segment(slug: &str) -> String {
    url::form_urlencoded::byte_serialize(slug.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}

pub(super) fn article_url(base: &str, id: u64, slug: &str) -> String {
    format!("{base}/news/{id}/{}", segment(slug))
}

pub async fn robots() -> laravel::Result<Response> {
    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    Ok(Response::new(format!("User-agent: *\nDisallow: /cp/\nDisallow: /cp$\n\nSitemap: {base}/sitemap.xml\nSitemap: {base}/news-sitemap.xml\n"))
        .with_header("content-type","text/plain; charset=utf-8"))
}

#[laravel::query]
pub struct SitemapQuery {
    pub page: Option<u64>,
}

pub async fn sitemap(Query(input): Query<SitemapQuery>) -> laravel::Result<Response> {
    render_sitemap(input.page, false).await
}

pub async fn news_sitemap(Query(input): Query<SitemapQuery>) -> laravel::Result<Response> {
    render_sitemap(input.page, true).await
}

#[derive(db::FromRow)]
struct SitemapEntry {
    id: u64,
    slug: String,
    title: String,
    updated_at: Timestamp,
    published_at: Option<Timestamp>,
}

fn xml(body: String) -> Response {
    Response::new(format!(r#"<?xml version="1.0" encoding="UTF-8"?>{body}"#))
        .with_header("content-type", "application/xml; charset=utf-8")
}

async fn render_sitemap(page: Option<u64>, news: bool) -> laravel::Result<Response> {
    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    let per_page = if news { 1000 } else { 5000 };
    let mut query =
        db::table("articles").filter(Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true));
    if news {
        let now = laravel::now();
        query = query.filter(
            Article::published_at.ge(now.minus(48.hours()).timestamp()) & Article::published_at.le(now.timestamp()),
        );
    }
    let pages = query.count().await?.div_ceil(per_page).max(1);
    let ns = "http://www.sitemaps.org/schemas/sitemap/0.9";
    if pages > 1 && page.is_none() {
        let file = if news { "news-sitemap.xml" } else { "sitemap.xml" };
        let mut index = format!(r#"<sitemapindex xmlns="{ns}">"#);
        for n in 1..=pages {
            index.push_str(&format!("<sitemap><loc>{base}/{file}?page={n}</loc></sitemap>"));
        }
        index.push_str("</sitemapindex>");
        return Ok(xml(index));
    }
    let page = page.unwrap_or(1);
    if page == 0 || page > pages {
        return Err(laravel::abort(404));
    }
    let entries: Vec<SitemapEntry> = query
        .select(["id", "slug", "title", "updated_at", "published_at"])
        .order_by(Article::id.asc())
        .for_page(page, per_page)
        .get()
        .await?;
    let mut out = format!(r#"<urlset xmlns="{ns}" xmlns:news="http://www.google.com/schemas/sitemap-news/0.9">"#);
    if !news && page == 1 {
        out.push_str(&format!("<url><loc>{base}/</loc></url>"));
        for category in Category::query()
            .filter(Category::is_active.eq(true))
            .order_by(Category::id.asc())
            .get()
            .await?
        {
            out.push_str(&format!(
                "<url><loc>{base}/category/{}</loc></url>",
                segment(&category.slug)
            ));
        }
    }
    let publication = if news {
        escape_xml(&SiteSetting::all_map().await["portal_name"])
    } else {
        String::new()
    };
    for entry in entries {
        let loc = escape_xml(&article_url(base, entry.id, &entry.slug));
        out.push_str(&format!("<url><loc>{loc}</loc><lastmod>{}</lastmod>", entry.updated_at));
        if news && let Some(date) = entry.published_at {
            let title = escape_xml(&entry.title);
            out.push_str(&format!("<news:news><news:publication><news:name>{publication}</news:name><news:language>bn</news:language></news:publication><news:publication_date>{date}</news:publication_date><news:title>{title}</news:title></news:news>"));
        }
        out.push_str("</url>");
    }
    out.push_str("</urlset>");
    Ok(xml(out))
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
