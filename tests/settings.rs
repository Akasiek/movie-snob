use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/settings").await.assert_redirect_to("/login");
    app.put("/settings/profile")
        .form([("username", "snob")])
        .await
        .assert_redirect_to("/login");
    app.put("/settings/password")
        .form([("password", "brand-new-password")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn users_see_their_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Edit");

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_username(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { username: "snob" }).await?;

    app.put("/settings/profile")
        .acting_as(&user)
        .from("/settings")
        .form([("username", "Bigger_Snob")])
        .await
        .assert_redirect_back_without_errors();

    user.refresh().await?;
    assert_eq!(user.username, "bigger_snob");

    Ok(())
}

#[laravel::test]
async fn users_can_keep_their_own_username(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "snob" }).await?;

    app.put("/settings/profile")
        .acting_as(&user)
        .from("/settings")
        .form([("username", "snob")])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn users_cannot_take_someone_elses_username(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "taken" }).await?;
    let user = User::factory().create().await?;

    app.put("/settings/profile")
        .acting_as(&user)
        .from("/settings")
        .form([("username", "Taken")])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings")
        .form([
            ("current_password", "wrong-password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings")
        .form([
            ("current_password", "password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "brand-new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
