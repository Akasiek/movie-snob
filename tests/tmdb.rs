use app::services::tmdb;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

fn search_response() -> serde_json::Value {
    json!({
        "page": 1,
        "total_pages": 1,
        "total_results": 1,
        "results": [{
            "id": 603,
            "title": "The Matrix",
            "original_title": "The Matrix",
            "release_date": "1999-03-31",
            "poster_path": "/matrix.jpg",
            "overview": "A hacker learns the truth.",
        }],
    })
}

fn details_response() -> serde_json::Value {
    json!({
        "id": 603,
        "title": "The Matrix",
        "original_title": "The Matrix",
        "release_date": "1999-03-31",
        "poster_path": "/matrix.jpg",
        "backdrop_path": null,
        "overview": "A hacker learns the truth.",
        "tagline": "Welcome to the Real World.",
        "runtime": 136,
        "genres": [{ "id": 878, "name": "Science Fiction" }],
        "credits": {
            "cast": [{ "id": 6384, "name": "Keanu Reeves", "character": "Neo", "profile_path": null }],
            "crew": [{ "id": 9339, "name": "Lana Wachowski", "job": "Director" }],
        },
    })
}

#[laravel::test]
async fn search_sends_an_authenticated_english_query(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("api.themoviedb.org/3/search/movie*", search_response())
        .prevent_stray_requests();

    let results = tmdb::search_movies("  The Matrix ", 1).await?;

    assert_eq!(results.results[0].id, 603);
    assert_eq!(results.results[0].title, "The Matrix");
    http.assert_sent(|request| {
        request.has_header("authorization", "Bearer test-token")
            && request.url().contains("language=en-US")
            && request.url().contains("query=the+matrix")
    });

    Ok(())
}

#[laravel::test]
async fn search_results_are_cached(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("api.themoviedb.org/*", search_response())
        .prevent_stray_requests();

    tmdb::search_movies("matrix", 1).await?;
    tmdb::search_movies("Matrix", 1).await?;

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn details_include_credits(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("api.themoviedb.org/3/movie/603*", details_response())
        .prevent_stray_requests();

    let movie = tmdb::movie_details(603).await?;
    tmdb::movie_details(603).await?;

    assert_eq!(movie.runtime, Some(136));
    assert_eq!(movie.credits.cast[0].character, "Neo");
    assert_eq!(movie.credits.crew[0].job, "Director");
    http.assert_sent_count(1);
    http.assert_sent(|request| request.url().contains("append_to_response=credits"));

    Ok(())
}

#[laravel::test]
async fn failed_responses_are_errors_and_not_cached(_app: Application) {
    let _http = client::fake().with("api.themoviedb.org/*", 500);

    assert!(tmdb::movie_details(603).await.is_err());
    assert!(!laravel::cache::has("tmdb:movie:603").await.unwrap());
}
