use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::movies;
use crate::models::{Movie, Rating, RatingPolicy, User};

/// Goes to the movie page, because the rating page is gone with the rating.
pub async fn destroy(Authenticated(user): Authenticated<User>, rating: Rating) -> laravel::Result<Redirect> {
    user.authorize(RatingPolicy::delete, &rating).await?;

    let movie = Movie::find_or_fail(rating.movie_id).await?;
    rating.delete().await?;
    inertia::flash("toast", "Rating deleted.")?;

    Ok(redirect!(movies::show, movie.tmdb_id))
}
