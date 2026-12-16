use laravel::event::Event;

#[derive(Event)]
pub struct ArticlePublished {
    pub article_id: u64,
}
