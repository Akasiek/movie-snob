use app::models::{Movie, Rating, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

mod support;

use support::details_response;

fn fake_tmdb() -> client::HttpFake {
    client::fake().with("api.themoviedb.org/3/movie/603*", details_response())
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.put("/movies/603/rating")
        .form([("score", "8")])
        .await
        .assert_redirect_to("/login");
    app.delete("/movies/603/rating").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_rate_a_movie(app: Application) -> laravel::Result<()> {
    let _http = fake_tmdb();
    let user = User::factory().create().await?;

    app.put("/movies/603/rating")
        .acting_as(&user)
        .from("/movies/603")
        .form([("score", "8"), ("review", "Whoa.")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("movies", json!({ "tmdb_id": 603, "title": "The Matrix" }))
        .await;
    app.assert_database_has("ratings", json!({ "user_id": user.id, "score": 8, "review": "Whoa." }))
        .await;

    Ok(())
}

#[laravel::test]
async fn rating_again_updates_the_same_rating(app: Application) -> laravel::Result<()> {
    let _http = fake_tmdb();
    let user = User::factory().create().await?;

    for form in [[("score", "8"), ("review", "Whoa.")], [("score", "6"), ("review", "")]] {
        app.put("/movies/603/rating")
            .acting_as(&user)
            .from("/movies/603")
            .form(form)
            .await
            .assert_redirect_back_without_errors();
    }

    app.assert_database_count("ratings", 1).await;
    app.assert_database_has("ratings", json!({ "user_id": user.id, "score": 6, "review": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn reviews_can_be_flagged_as_spoilers(app: Application) -> laravel::Result<()> {
    let _http = fake_tmdb();
    let user = User::factory().create().await?;

    app.put("/movies/603/rating")
        .acting_as(&user)
        .from("/movies/603")
        .form([("score", "8"), ("review", "Neo is the One."), ("has_spoilers", "on")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("ratings", json!({ "user_id": user.id, "has_spoilers": true }))
        .await;
    app.get("/movies/603")
        .await
        .assert_inertia()
        .equals("ratings.data.0.has_spoilers", true);

    // Browsers omit an unchecked checkbox, so a missing field clears the flag.
    app.put("/movies/603/rating")
        .acting_as(&user)
        .from("/movies/603")
        .form([("score", "8"), ("review", "Great movie.")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("ratings", json!({ "user_id": user.id, "has_spoilers": false }))
        .await;

    Ok(())
}

#[laravel::test]
async fn invalid_ratings_are_rejected(app: Application) -> laravel::Result<()> {
    let _http = fake_tmdb();
    let user = User::factory().create().await?;
    let long_review = "a".repeat(5001);

    for score in ["", "0", "11", "abc"] {
        app.put("/movies/603/rating")
            .acting_as(&user)
            .from("/movies/603")
            .form([("score", score)])
            .await
            .assert_redirect_back_with_errors(&["score"]);
    }

    app.put("/movies/603/rating")
        .acting_as(&user)
        .from("/movies/603")
        .form([("score", "8"), ("review", long_review.as_str())])
        .await
        .assert_redirect_back_with_errors(&["review"]);

    app.assert_database_empty("ratings").await;

    Ok(())
}

#[laravel::test]
async fn a_rating_cannot_be_saved_for_someone_else(app: Application) -> laravel::Result<()> {
    let _http = fake_tmdb();
    let user = User::factory().create().await?;
    let victim = User::factory().create().await?;
    let victim_id = victim.id.to_string();

    app.put("/movies/603/rating")
        .acting_as(&user)
        .from("/movies/603")
        .form([("score", "1"), ("user_id", victim_id.as_str())])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("ratings", json!({ "user_id": user.id })).await;
    app.assert_database_missing("ratings", json!({ "user_id": victim.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn movies_unknown_to_tmdb_cannot_be_rated(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.themoviedb.org/*", 404);
    let user = User::factory().create().await?;

    app.put("/movies/999999999/rating")
        .acting_as(&user)
        .form([("score", "8")])
        .await
        .assert_not_found();

    app.assert_database_empty("movies").await;

    Ok(())
}

#[laravel::test]
async fn users_delete_only_their_own_rating(app: Application) -> laravel::Result<()> {
    let movie = create!(Movie::factory() { tmdb_id: 603_u64 }).await?;
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Rating::factory() { user: &user, movie: &movie }).await?;
    create!(Rating::factory() { user: &other, movie: &movie }).await?;

    app.delete("/movies/603/rating")
        .acting_as(&user)
        .from("/movies/603")
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_missing("ratings", json!({ "user_id": user.id }))
        .await;
    app.assert_database_has("ratings", json!({ "user_id": other.id })).await;

    Ok(())
}

#[laravel::test]
async fn the_movie_page_shows_ratings(app: Application) -> laravel::Result<()> {
    let _http = fake_tmdb();
    let movie = create!(Movie::factory() { tmdb_id: 603_u64 }).await?;
    let user = create!(User::factory() { username: "snob" }).await?;
    create!(Rating::factory() { user: &user, movie: &movie, score: 6_i16 }).await?;
    create!(Rating::factory() { movie: &movie, score: 9_i16 }).await?;

    app.get("/movies/603")
        .await
        .assert_inertia()
        .equals("stats.average", 7.5)
        .equals("stats.count", 2)
        .has_count("ratings.data", 2)
        .equals("ratings.data.1.username", "snob")
        .missing("ratings.data.1.email")
        .equals("my_rating", serde_json::Value::Null);

    app.get("/movies/603")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("my_rating.score", 6);

    Ok(())
}

#[laravel::test]
async fn profiles_show_only_that_users_ratings(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "snob" }).await?;
    create!(Rating::factory() { user: &user }).await?;
    Rating::factory().create().await?;

    app.get("/u/snob")
        .await
        .assert_inertia()
        .component("users/Show")
        .equals("username", "snob")
        .missing("email")
        .has_count("ratings.data", 1)
        .equals("ratings.data.0.username", "snob");

    Ok(())
}

#[laravel::test]
async fn unknown_profiles_are_not_found(app: Application) {
    app.get("/u/nobody").await.assert_not_found();
}

#[laravel::test]
async fn the_home_page_shows_the_latest_ratings_first(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.themoviedb.org/*", support::search_response());
    let movie = create!(Movie::factory() { title: "Older" }).await?;
    create!(Rating::factory() { movie: &movie }).await?;
    app.travel(1.hours());
    let movie = create!(Movie::factory() { title: "Newer" }).await?;
    create!(Rating::factory() { movie: &movie }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("ratings.data", 2)
        .equals("ratings.data.0.movie.title", "Newer")
        .equals("ratings.data.1.movie.title", "Older");

    Ok(())
}
