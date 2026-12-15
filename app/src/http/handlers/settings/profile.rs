use laravel::auth::Authenticated;
use laravel::inertia::{self, Page};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[transform(lowercase)]
    #[validate(
        required,
        regex(r"\A[a-z0-9_]{3,63}\z").message("Use 3–63 lowercase letters, numbers or underscores."),
        unique(User::username, ignore = user),
    )]
    username: String,
}

pub async fn edit() -> Page {
    inertia::render("settings/Edit", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user {
        username: &form.username
    })
    .await?;

    inertia::flash("toast", "Username updated.")?;

    Ok(Redirect::back())
}
