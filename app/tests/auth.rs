use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_and_register_pages(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");
}

#[laravel::test]
async fn logged_in_users_are_sent_home_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "snob@example.com", password: "password" }).await?;

    app.post("/login")
        .form([
            ("email", "Snob@Example.com"),
            ("password", "password"),
            ("remember", "on"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

// Inertia's <Form> sends the ticked checkbox as the JSON string "on".
#[laravel::test]
async fn the_remember_checkbox_works_from_inertia_forms(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;

    app.post("/login")
        .header("X-Inertia", "true")
        .json(serde_json::json!({ "email": user.email, "password": "password", "remember": "on" }))
        .await
        .assert_authenticated_as(&user);

    user.refresh().await?;
    assert!(user.remember_token.is_some());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_does_not_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_is_locked_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_successful_login_resets_the_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wrong = [("email", user.email.as_str()), ("password", "wrong-password")];
    let right = [("email", user.email.as_str()), ("password", "password")];

    for _ in 0..4 {
        app.post("/login").from("/login").form(wrong).await;
    }
    app.post("/login").form(right).await.assert_authenticated_as(&user);

    for _ in 0..4 {
        app.post("/login").from("/login").form(wrong).await;
    }
    app.post("/login").form(right).await.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_log_out(app: Application) {
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn visitors_can_register_with_a_lowercase_username(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("username", "Movie_Snob"),
            ("email", "Snob@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    let user = User::first_where(User::username.eq("movie_snob"))
        .await?
        .expect("user was created");
    assert_eq!(user.email, "snob@example.com");

    Ok(())
}

#[laravel::test]
async fn usernames_must_match_the_allowed_format(app: Application) {
    for username in ["ab", "has space", "dash-ed", &"a".repeat(64)] {
        app.post("/register")
            .from("/register")
            .form([
                ("username", username),
                ("email", "snob@example.com"),
                ("password", "correct-horse-battery"),
                ("password_confirmation", "correct-horse-battery"),
            ])
            .await
            .assert_redirect_back_with_errors(&["username"])
            .assert_guest();
    }
}

#[laravel::test]
async fn usernames_are_unique_regardless_of_case(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "snob" }).await?;

    app.post("/register")
        .from("/register")
        .form([
            ("username", "SNOB"),
            ("email", "other@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    Ok(())
}

#[laravel::test]
async fn pages_share_only_the_username_and_role_of_the_logged_in_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "snob" }).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.username", "snob")
        .equals("auth.user.is_admin", false)
        .missing("auth.user.email");

    app.get("/")
        .await
        .assert_inertia()
        .equals("auth.user", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn registration_needs_a_confirmed_password(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("username", "snob"),
            ("email", "snob@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}

#[laravel::test]
async fn emails_are_unique_regardless_of_case(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "snob@example.com" }).await?;

    app.post("/register")
        .from("/register")
        .form([
            ("username", "another_snob"),
            ("email", "SNOB@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}
