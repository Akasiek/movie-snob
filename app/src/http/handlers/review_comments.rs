use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Rating, ReviewComment, User};

#[laravel::input(fills = ReviewComment)]
#[validate(authenticated)]
pub struct CommentForm {
    #[validate(required, max_length(2000), label = "comment")]
    body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    rating: Rating,
    Valid(form): Valid<CommentForm>,
) -> laravel::Result<Redirect> {
    if rating.review.is_none() {
        return Err(laravel::abort(404));
    }

    create!(ReviewComment {
        user: &user,
        rating: &rating,
        ..form
    })
    .await?;
    inertia::flash("toast", "Comment added.")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut comment: ReviewComment,
    Valid(form): Valid<CommentForm>,
) -> laravel::Result<Redirect> {
    ensure_owner(&user, &comment)?;
    update!(comment { ..form }).await?;
    inertia::flash("toast", "Comment updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, comment: ReviewComment) -> laravel::Result<Redirect> {
    ensure_owner(&user, &comment)?;
    comment.delete().await?;
    inertia::flash("toast", "Comment deleted.")?;

    Ok(Redirect::back())
}

fn ensure_owner(user: &User, comment: &ReviewComment) -> laravel::Result<()> {
    if comment.user_id == user.id {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

/// Only the username leaves the server; `User` would also serialize the email.
#[derive(Serialize)]
pub struct CommentCard {
    id: u64,
    username: String,
    body: String,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl From<ReviewComment> for CommentCard {
    fn from(comment: ReviewComment) -> Self {
        CommentCard {
            id: comment.id,
            username: comment.user.username.clone(),
            body: comment.body,
            created_at: comment.created_at,
            updated_at: comment.updated_at,
        }
    }
}

// shortcut: loads every comment of a review, add pagination if threads get long.
pub async fn of_rating(rating_id: u64) -> laravel::Result<Vec<CommentCard>> {
    let comments = ReviewComment::query()
        .filter(ReviewComment::rating_id.eq(rating_id))
        .with(ReviewComment::user)
        .order_by(ReviewComment::created_at.asc())
        .order_by(ReviewComment::id.asc())
        .get()
        .await?;

    Ok(comments.into_iter().map(CommentCard::from).collect())
}
