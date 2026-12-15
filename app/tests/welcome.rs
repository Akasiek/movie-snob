use laravel::http::client;
use laravel::testing::prelude::*;

mod support;

use support::search_response;

#[laravel::test]
async fn the_welcome_page_shows_trending_movies(app: Application) {
    // Trending uses the same paginated shape as search.
    let _http = client::fake().with("api.themoviedb.org/3/trending/movie/week*", search_response());

    app.get("/")
        .await
        .assert_inertia()
        .component("Welcome")
        .has_count("trending", 1)
        .equals("trending.0.title", "The Matrix");
}

#[laravel::test]
async fn the_welcome_page_renders_when_tmdb_is_down(app: Application) {
    let _http = client::fake().with("api.themoviedb.org/*", 500);

    app.get("/").await.assert_inertia().has_count("trending", 0);
}
