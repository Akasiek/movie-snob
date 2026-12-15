use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::http::handlers::ratings;
use crate::models::{Rating, User};
use crate::services::tmdb;

#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let trending = trending_movies().await;
    let viewer = auth.user().await?;
    let ratings = ratings::latest(Rating::query(), viewer.as_ref()).await?;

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
