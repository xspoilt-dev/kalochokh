use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::publish_article;
use crate::models::{Article, ArticlePolicy, ArticleStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct BulkArticleInput {
    #[validate(required)]
    pub ids: Vec<u64>,
    #[validate(
        required,
        one_of(
            "publish",
            "draft",
            "archive",
            "delete",
            "feature",
            "unfeature",
            "breaking",
            "unbreaking",
            "web",
            "unweb",
            "review"
        )
    )]
    pub action: String,
    pub delete_confirmation: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkArticleInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    if input.ids.len() > 1000 {
        invalid!(ids => "Select at most 1,000 articles per operation.");
    }
    if input.action == "delete" && input.delete_confirmation.as_deref() != Some("DELETE") {
        invalid!(delete_confirmation => "Type DELETE to permanently delete selected articles.");
    }

    let articles = Article::query().filter(Article::id.is_in(&input.ids)).get().await?;

    let count = articles.len();
    match input.action.as_str() {
        "publish" => {
            if articles
                .iter()
                .any(|a| a.body.trim().is_empty() || crate::services::news_scrap::untouched_source(a))
            {
                invalid!(ids => "Selection includes unfinished imports. Save a report for each before publishing.");
            }
            for article in articles {
                publish_article(article).await?;
            }
            inertia::flash("toast", format!("Published {count} selected."))?;
        }
        "draft" => {
            for mut article in articles {
                update!(article {
                    status: ArticleStatus::Draft,
                    scheduled_at: None::<laravel::time::Timestamp>,
                })
                .await?;
            }
            inertia::flash("toast", format!("Moved to drafts ({count})."))?;
        }
        "archive" => {
            for mut article in articles {
                update!(article {
                    status: ArticleStatus::Archived,
                    scheduled_at: None::<laravel::time::Timestamp>,
                })
                .await?;
            }
            inertia::flash("toast", format!("Archived {count} selected."))?;
        }
        "delete" => {
            for article in articles {
                article.delete().await?;
            }
            inertia::flash("toast", format!("Deleted {count} selected."))?;
        }
        action => {
            for mut article in articles {
                match action {
                    "feature" | "unfeature" => {
                        update!(article {
                            is_featured: action == "feature"
                        })
                        .await?
                    }
                    "breaking" | "unbreaking" => {
                        update!(article {
                            is_breaking: action == "breaking"
                        })
                        .await?
                    }
                    "web" | "unweb" => {
                        update!(article {
                            publish_web: action == "web"
                        })
                        .await?
                    }
                    "review" => {
                        update!(article {
                            status: ArticleStatus::PendingReview,
                            scheduled_at: None::<laravel::time::Timestamp>
                        })
                        .await?
                    }
                    _ => unreachable!(),
                };
            }
            inertia::flash("toast", format!("Updated {count} selected."))?;
        }
    }

    Ok(Redirect::back())
}
