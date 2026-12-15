use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::ratings;
use crate::models::{Rating, User};

pub async fn show(Params(username): Params<String>) -> laravel::Result<Page> {
    let user = User::query()
        .filter(User::username.eq(&username))
        .first_or_fail()
        .await?;
    let ratings = ratings::latest(Rating::query().filter(Rating::user_id.eq(user.id))).await?;

    Ok(inertia::render(
        "users/Show",
        props! { username => user.username, ratings },
    ))
}
