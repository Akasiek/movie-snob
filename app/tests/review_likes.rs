use app::models::{Movie, Rating, ReviewLike, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

mod support;

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) -> laravel::Result<()> {
    let rating = Rating::factory().create().await?;
    let url = format!("/ratings/{}/like", rating.id);

    app.put(&url).await.assert_redirect_to("/login");
    app.delete(&url).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn users_can_like_a_review_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rating = Rating::factory().create().await?;
    let url = format!("/ratings/{}/like", rating.id);

    for _ in 0..2 {
        app.put(&url)
            .acting_as(&user)
            .from("/")
            .await
            .assert_redirect_back_without_errors();
    }

    app.assert_database_count("review_likes", 1).await;
    app.assert_database_has("review_likes", json!({ "user_id": user.id, "rating_id": rating.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn ratings_without_a_review_can_be_liked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rating = create!(Rating::factory() { review: None::<String> }).await?;

    app.put(format!("/ratings/{}/like", rating.id))
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("review_likes", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_remove_only_their_own_like(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let rating = Rating::factory().create().await?;
    create!(ReviewLike::factory() { user: &user, rating: &rating }).await?;
    create!(ReviewLike::factory() { user: &other, rating: &rating }).await?;

    app.delete(format!("/ratings/{}/like", rating.id))
        .acting_as(&user)
        .from("/")
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_missing("review_likes", json!({ "user_id": user.id }))
        .await;
    app.assert_database_has("review_likes", json!({ "user_id": other.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn rating_lists_show_likes(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.themoviedb.org/3/movie/603*", support::details_response());
    let movie = create!(Movie::factory() { tmdb_id: 603_u64 }).await?;
    let user = User::factory().create().await?;
    let rating = create!(Rating::factory() { movie: &movie }).await?;
    create!(ReviewLike::factory() { user: &user, rating: &rating }).await?;
    create!(ReviewLike::factory() { rating: &rating }).await?;

    app.get("/movies/603")
        .await
        .assert_inertia()
        .equals("ratings.data.0.likes_count", 2)
        .equals("ratings.data.0.liked", false);

    app.get("/movies/603")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("ratings.data.0.liked", true);

    Ok(())
}
