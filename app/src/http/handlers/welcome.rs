use laravel::inertia::{self, Page, props};

use crate::http::handlers::ratings;
use crate::models::Rating;
use crate::services::tmdb;

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let trending = trending_movies().await;
    let ratings = ratings::latest(Rating::query()).await?;

    Ok(inertia::render("Welcome", props! { trending, ratings }))
}

/// The home page still works without TMDB, so a failure only hides the trending row.
async fn trending_movies() -> Vec<tmdb::MovieSummary> {
    tmdb::trending_movies()
        .await
        .map(|movies| movies.into_iter().take(10).collect())
        .unwrap_or_else(|error| {
            laravel::report(error);

            Vec::new()
        })
}
