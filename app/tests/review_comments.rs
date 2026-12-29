use app::models::{Rating, ReviewComment, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

mod support;

#[laravel::test]
async fn guests_can_read_but_not_write_comments(app: Application) -> laravel::Result<()> {
    let rating = Rating::factory().create().await?;
    let comment = create!(ReviewComment::factory() { rating: &rating }).await?;

    app.get(format!("/ratings/{}", rating.id))
        .await
        .assert_inertia()
        .component("ratings/Show")
        .has_count("comments", 1);

    app.post(format!("/ratings/{}/comments", rating.id))
        .form([("body", "Hi")])
        .await
        .assert_redirect_to("/login");
    app.put(format!("/comments/{}", comment.id))
        .form([("body", "Hi")])
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/comments/{}", comment.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn users_can_comment_on_a_review(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rating = Rating::factory().create().await?;
    let url = format!("/ratings/{}/comments", rating.id);

    app.post(&url)
        .acting_as(&user)
        .from("/")
        .form([("body", "Fair point.")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "review_comments",
        json!({ "user_id": user.id, "rating_id": rating.id, "body": "Fair point." }),
    )
    .await;

    let long_body = "a".repeat(2001);
    for body in ["", long_body.as_str()] {
        app.post(&url)
            .acting_as(&user)
            .from("/")
            .form([("body", body)])
            .await
            .assert_redirect_back_with_errors(&["body"]);
    }

    app.assert_database_count("review_comments", 1).await;

    Ok(())
}

#[laravel::test]
async fn ratings_without_a_review_can_be_commented_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rating = create!(Rating::factory() { review: None::<String> }).await?;

    app.post(format!("/ratings/{}/comments", rating.id))
        .acting_as(&user)
        .from("/")
        .form([("body", "Hi")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("review_comments", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_edit_and_delete_only_their_own_comments(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let comment = create!(ReviewComment::factory() { user: &user, body: "Typo" }).await?;
    let url = format!("/comments/{}", comment.id);

    app.put(&url)
        .acting_as(&other)
        .form([("body", "Hijacked")])
        .await
        .assert_forbidden();
    app.delete(&url).acting_as(&other).await.assert_forbidden();

    app.put(&url)
        .acting_as(&user)
        .from("/")
        .form([("body", "Fixed")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("review_comments", json!({ "id": comment.id, "body": "Fixed" }))
        .await;

    app.delete(&url)
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_empty("review_comments").await;

    Ok(())
}

#[laravel::test]
async fn rating_lists_show_comment_counts(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.themoviedb.org/*", support::search_response());
    let rating = Rating::factory().create().await?;
    create!(ReviewComment::factory() { rating: &rating }).await?;
    create!(ReviewComment::factory() { rating: &rating }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("ratings.data.0.comments_count", 2);

    Ok(())
}
