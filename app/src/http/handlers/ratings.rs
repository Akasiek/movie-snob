use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::inertia;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::movies::not_found_on_tmdb;
use crate::models::{Movie, Rating, ReviewLike, User};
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
    likes_count: u64,
    liked: bool,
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
            likes_count: rating.likes.count(),
            liked: rating.likes.exists(),
            created_at: rating.created_at,
        }
    }
}

pub async fn latest(query: Builder<Rating>, viewer: Option<&User>) -> laravel::Result<Paginator<RatingCard>> {
    // Guests get id 0, which matches no like; without `with_exists`, `exists()` would fall back to the count.
    let viewer_id = viewer.map_or(0, |viewer| viewer.id);
    let ratings = query
        .with((Rating::user, Rating::movie))
        .with_count(Rating::likes)
        .with_exists(Rating::likes.query(|likes| likes.filter(ReviewLike::user_id.eq(viewer_id))))
        .order_by(Rating::created_at.desc())
        .order_by(Rating::id.desc())
        .paginate(10)
        .await?;

    Ok(ratings.map(RatingCard::from))
}
