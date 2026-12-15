use laravel::inertia::{self, Page, props};

use crate::http::handlers::ratings;
use crate::models::Rating;

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let ratings = ratings::latest(Rating::query()).await?;

    Ok(inertia::render("Welcome", props! { ratings }))
}
