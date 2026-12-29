use app::models::{Movie, Rating, ReviewComment, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_delete_any_review(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let movie = create!(Movie::factory() { tmdb_id: 603_u64 }).await?;
    let rating = create!(Rating::factory() { movie: &movie }).await?;

    app.delete(format!("/ratings/{}", rating.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/movies/603");
    app.assert_database_empty("ratings").await;

    Ok(())
}

#[laravel::test]
async fn others_cannot_delete_a_review(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rating = Rating::factory().create().await?;
    let url = format!("/ratings/{}", rating.id);

    app.delete(&url).await.assert_redirect_to("/login");
    app.delete(&url).acting_as(&user).await.assert_forbidden();
    app.assert_database_count("ratings", 1).await;

    Ok(())
}

#[laravel::test]
async fn admins_delete_but_never_edit_other_peoples_comments(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let comment = ReviewComment::factory().create().await?;
    let url = format!("/comments/{}", comment.id);

    app.put(&url)
        .acting_as(&admin)
        .form([("body", "Rewritten")])
        .await
        .assert_forbidden();
    app.delete(&url)
        .acting_as(&admin)
        .from("/")
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_empty("review_comments").await;

    Ok(())
}

#[laravel::test]
async fn visitors_cannot_register_as_admins(app: Application) {
    app.post("/register")
        .form([
            ("username", "snob"),
            ("email", "snob@example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
            ("is_admin", "true"),
        ])
        .await;

    app.assert_database_has("users", json!({ "username": "snob", "is_admin": false }))
        .await;
}

#[laravel::test]
async fn the_console_grants_and_revokes_the_role(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { email: "snob@example.com" }).await?;

    app.command("users:admin Snob@example.com").await.assert_successful();
    user.refresh().await?;
    assert!(user.is_admin);

    app.command("users:admin snob@example.com --revoke")
        .await
        .assert_successful();
    user.refresh().await?;
    assert!(!user.is_admin);

    app.command("users:admin nobody@example.com").await.assert_failed();

    Ok(())
}
