use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::inertia;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::movies::not_found_on_tmdb;
use crate::models::{Movie, Rating, User};
use crate::services::tmdb;

#[laravel::input(fills = Rating)]
#[validate(authenticated)]
pub struct UpdateRating {
    #[validate(required, min_value(1), max_value(10))]
    score: i16,
    #[validate(max_length(5000))]
    review: Option<String>,
    #[serde(default)]
    has_spoilers: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(tmdb_id): Params<u64>,
    Valid(form): Valid<UpdateRating>,
) -> laravel::Result<Redirect> {
    let details = tmdb::movie_details(tmdb_id).await.map_err(not_found_on_tmdb)?;
    Movie::sync(&details).await?;
    let movie = Movie::query()
        .filter(Movie::tmdb_id.eq(tmdb_id))
        .first_or_fail()
        .await?;

    Rating::update_or_create(Rating::user_id.eq(user.id) & Rating::movie_id.eq(movie.id), form).await?;

    inertia::flash("toast", "Rating saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(tmdb_id): Params<u64>,
) -> laravel::Result<Redirect> {
    Rating::query()
        .filter(Rating::user_id.eq(user.id) & Rating::of_movie(tmdb_id))
        .delete()
        .await?;

    inertia::flash("toast", "Rating deleted.")?;

    Ok(Redirect::back())
}

/// Only the username leaves the server; `User` would also serialize the email.
#[derive(Serialize)]
pub struct RatingCard {
    id: u64,
    username: String,
    movie: Movie,
    score: i16,
    review: Option<String>,
    has_spoilers: bool,
    created_at: Timestamp,
}

impl From<Rating> for RatingCard {
    fn from(rating: Rating) -> Self {
        RatingCard {
            id: rating.id,
            username: rating.user.username.clone(),
            movie: (*rating.movie).clone(),
            score: rating.score,
            review: rating.review,
            has_spoilers: rating.has_spoilers,
            created_at: rating.created_at,
        }
    }
}

pub async fn latest(query: Builder<Rating>) -> laravel::Result<Paginator<RatingCard>> {
    let ratings = query
        .with((Rating::user, Rating::movie))
        .order_by(Rating::created_at.desc())
        .order_by(Rating::id.desc())
        .paginate(10)
        .await?;

    Ok(ratings.map(RatingCard::from))
}
