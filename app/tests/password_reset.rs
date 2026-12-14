use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_back_without_errors();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("email", user.email.as_str());

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "brand-new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_answer_and_no_mail(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect_back_without_errors();

    assert!(mail.queued::<ResetPasswordEmail>().is_empty());
}

#[laravel::test]
async fn an_invalid_token_does_not_reset_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .from("/reset-password/bogus")
        .form([
            ("token", "bogus"),
            ("email", user.email.as_str()),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn reset_link_requests_are_limited_per_ip(app: Application) {
    let _mail = mail::fake();

    for _ in 0..5 {
        app.post("/forgot-password")
            .from("/forgot-password")
            .form([("email", "nobody@example.com")])
            .await
            .assert_redirect_back_without_errors();
    }

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn logged_in_users_are_sent_home_from_the_reset_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/forgot-password")
        .acting_as(&user)
        .await
        .assert_redirect_to("/");
    app.get("/reset-password/some-token")
        .acting_as(&user)
        .await
        .assert_redirect_to("/");

    Ok(())
}
