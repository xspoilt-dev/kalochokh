use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};

use crate::models::{Article, ArticleStatus, Category, SiteSetting};

pub async fn show() -> laravel::Result<Page> {
    let settings = SiteSetting::all_map().await;
    let name = &settings["portal_name"];
    let fallback = format!("{name} — {}", settings["portal_tagline"]);
    let title = settings
        .get("homepage_title")
        .filter(|s| !s.is_empty())
        .unwrap_or(&fallback);
    let description = settings
        .get("homepage_description")
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("বাংলাদেশের অনলাইন বাংলা সংবাদ পোর্টাল। জাতীয়, রাজনীতি, অর্থনীতি, বিশ্ব, খেলা, প্রযুক্তি ও বিনোদনের সর্বশেষ খবর।");
    head::merge(
        Head::new()
            .exact_title(title)
            .description(description)
            .og_type(OgType::Website)
            .schema(
                laravel::head::schema::Thing::new("WebSite")
                    .set("name", name)
                    .set("url", laravel::config().app.url.to_string())
                    .set("inLanguage", "bn"),
            ),
    );

    let published_filter = Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true);

    let featured_articles = Article::query()
        .with(Article::category)
        .filter(published_filter.clone() & Article::is_featured.eq(true))
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .limit(4)
        .get()
        .await?;

    let latest_articles = Article::query()
        .with(Article::category)
        .filter(published_filter.clone())
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .limit(14)
        .get()
        .await?;

    let mut hero_slides = SiteSetting::front_page().await?;
    for candidate in featured_articles.iter().chain(&latest_articles) {
        if hero_slides.len() >= 3 {
            break;
        }
        if !hero_slides.iter().any(|existing| existing.id == candidate.id) {
            hero_slides.push(candidate.clone());
        }
    }

    let lead = hero_slides.first().cloned();
    let hero_ids: Vec<u64> = hero_slides.iter().map(|a| a.id).collect();

    let grid_articles: Vec<Article> = latest_articles
        .iter()
        .filter(|article| !hero_ids.contains(&article.id))
        .take(8)
        .cloned()
        .collect();

    let most_read = Article::query()
        .with(Article::category)
        .filter(published_filter)
        .order_by(Article::views_count.desc())
        .order_by(Article::id.desc())
        .limit(5)
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::sort_order.asc())
        .order_by(Category::id.asc())
        .get()
        .await?;

    let mut shown = hero_ids;
    shown.extend(grid_articles.iter().map(|a| a.id));
    let mut sections = Vec::new();
    for category in categories.into_iter().take(12) {
        let articles = Article::query()
            .with(Article::category)
            .filter(
                Article::status.eq(ArticleStatus::Published)
                    & Article::publish_web.eq(true)
                    & Article::category_id.eq(category.id)
                    & Article::id.is_not_in(&shown),
            )
            .order_by(Article::published_at.desc())
            .order_by(Article::id.desc())
            .limit(4)
            .get()
            .await?;

        if !articles.is_empty() {
            sections.push(serde_json::json!({
                "category": category,
                "articles": articles,
            }));
        }
    }

    Ok(inertia::render(
        "Public/Home",
        props! {
            leadArticle => lead,
            heroSlides => hero_slides,
            latest => latest_articles,
            gridArticles => grid_articles,
            mostRead => most_read,
            categorySections => sections,
        },
    ))
}
