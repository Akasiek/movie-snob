use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[transform(lowercase)]
    #[validate(
        required,
        regex(r"\A[a-z0-9_]{3,63}\z").message("Use 3–63 lowercase letters, numbers or underscores."),
        unique(User::username),
    )]
    username: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", ())
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        username: &form.username,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(welcome::show))
}
