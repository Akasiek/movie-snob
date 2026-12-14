use app::models::Movie;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

mod support;

use support::{details_response, search_response};

#[laravel::test]
async fn searching_shows_tmdb_results(app: Application) {
    let _http = client::fake()
        .with("api.themoviedb.org/3/search/movie*", search_response())
        .prevent_stray_requests();

    app.get("/movies?q=matrix")
        .await
        .assert_inertia()
        .component("movies/Index")
        .equals("search.q", "matrix")
        .equals("results.results.0.title", "The Matrix");
}

#[laravel::test]
async fn an_empty_search_does_not_call_tmdb(app: Application) {
    let _http = client::fake().prevent_stray_requests();

    app.get("/movies?q=++")
        .await
        .assert_inertia()
        .equals("results", serde_json::Value::Null);
}

#[laravel::test]
async fn an_overlong_search_is_dropped(app: Application) {
    let _http = client::fake().prevent_stray_requests();
    let query = "a".repeat(101);

    app.get(format!("/movies?q={query}"))
        .await
        .assert_inertia()
        .equals("search.q", "")
        .equals("results", serde_json::Value::Null);
}

#[laravel::test]
async fn the_movie_page_shows_tmdb_details(app: Application) {
    let _http = client::fake()
        .with("api.themoviedb.org/3/movie/603*", details_response())
        .prevent_stray_requests();

    app.get("/movies/603")
        .await
        .assert_inertia()
        .component("movies/Show")
        .equals("movie.title", "The Matrix")
        .equals("movie.release_year", 1999)
        .equals("movie.directors", ["Lana Wachowski"])
        .equals("movie.cast.0.character", "Neo");
}

#[laravel::test]
async fn a_movie_missing_on_tmdb_is_not_found(app: Application) {
    let _http = client::fake().with("api.themoviedb.org/*", 404);

    app.get("/movies/999999999").await.assert_not_found();
}

#[laravel::test]
async fn viewing_a_movie_does_not_store_it(app: Application) {
    let _http = client::fake().with("api.themoviedb.org/3/movie/603*", details_response());

    app.get("/movies/603").await.assert_ok();

    app.assert_database_empty("movies").await;
}

#[laravel::test]
async fn a_stale_snapshot_is_refreshed_on_view(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.themoviedb.org/3/movie/603*", details_response());
    create!(Movie::factory() { tmdb_id: 603_u64, title: "Old title" }).await?;

    app.travel(8.days());
    app.get("/movies/603").await.assert_ok();

    app.assert_database_has("movies", json!({ "tmdb_id": 603, "title": "The Matrix" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_fresh_snapshot_is_left_alone(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.themoviedb.org/3/movie/603*", details_response());
    create!(Movie::factory() { tmdb_id: 603_u64, title: "Old title" }).await?;

    app.travel(6.days());
    app.get("/movies/603").await.assert_ok();

    app.assert_database_has("movies", json!({ "tmdb_id": 603, "title": "Old title" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn local_pages_work_while_tmdb_is_down(app: Application) {
    let _http = client::fake().with("api.themoviedb.org/*", 503);

    app.get("/").await.assert_ok();
    app.get("/login").await.assert_ok();
}
