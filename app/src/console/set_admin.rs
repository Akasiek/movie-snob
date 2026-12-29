use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Grant or revoke the administrator role.
#[command("users:admin")]
pub async fn set_admin(
    /// The email of the user.
    email: String,
    /// Take the role away instead.
    #[arg(long)]
    revoke: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut user = User::query()
        .filter(User::email.eq(email.to_lowercase()))
        .first_or_fail()
        .await?;

    update!(user { is_admin: !revoke }).await?;

    let role = if revoke { "a regular user" } else { "an administrator" };
    console.success(format!("`{}` is now {role}.", user.username));

    Ok(())
}
