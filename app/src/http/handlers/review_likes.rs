use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Rating, ReviewLike, User};

pub async fn update(Authenticated(user): Authenticated<User>, rating: Rating) -> laravel::Result<Redirect> {
    if rating.review.is_none() {
        return Err(laravel::abort(404));
    }

    ReviewLike::first_or_create(
        ReviewLike::user_id.eq(user.id) & ReviewLike::rating_id.eq(rating.id),
        create!(ReviewLike {
            user_id: user.id,
            rating_id: rating.id
        }),
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, rating: Rating) -> laravel::Result<Redirect> {
    ReviewLike::query()
        .filter(ReviewLike::user_id.eq(user.id) & ReviewLike::rating_id.eq(rating.id))
        .delete()
        .await?;

    Ok(Redirect::back())
}
