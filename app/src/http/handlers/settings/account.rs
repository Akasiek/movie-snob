use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    current_password: Password,
}

/// Ratings, likes and comments go with the user through `ON DELETE CASCADE`.
pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    let user = auth.user().await?.ok_or_else(|| laravel::abort(401))?;

    auth.logout().await?;
    user.delete().await?;
    inertia.clear_history();
    inertia::flash("toast", "Account deleted.")?;

    Ok(Redirect::to("/"))
}
