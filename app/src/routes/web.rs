use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{movies, ratings, review_likes, settings, users, welcome};
use crate::routes::auth;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/movies", movies::index);
    route.get("/movies/{tmdb_id}", movies::show);
    route.get("/u/{username}", users::show);

    auth::routes(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/settings", settings::profile::edit);
        route.put("/settings/profile", settings::profile::update);
        route.put("/settings/password", settings::password::update);
        route.put("/movies/{tmdb_id}/rating", ratings::update);
        route.delete("/movies/{tmdb_id}/rating", ratings::destroy);
        route.put("/ratings/{rating}/like", review_likes::update);
        route.delete("/ratings/{rating}/like", review_likes::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
