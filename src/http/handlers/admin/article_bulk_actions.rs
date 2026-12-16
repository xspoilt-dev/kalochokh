use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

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
            "review"
        )
    )]
    pub action: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkArticleInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::publish, ()).await?;

    let articles = Article::query().filter(Article::id.is_in(&input.ids)).get().await?;

    let count = articles.len();
    match input.action.as_str() {
        "publish" => {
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
