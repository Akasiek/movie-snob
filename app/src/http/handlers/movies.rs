use laravel::auth::Auth;
use laravel::http::client;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::ratings;
use crate::models::{Movie, Rating, User};
use crate::services::tmdb::{self, CastMember, MovieDetails};

#[laravel::query]
#[derive(Serialize)]
pub struct Search {
    // Capped because the query is part of the TMDB cache key.
    #[default]
    #[validate(max_length(100))]
    q: String,
    #[default = 1]
    #[validate(min_value(1), max_value(500))]
    page: u32,
}

pub async fn index(Query(search): Query<Search>) -> laravel::Result<Page> {
    let results = match search.q.trim() {
        "" => None,
        query => Some(tmdb::search_movies(query, search.page).await?),
    };

    Ok(inertia::render("movies/Index", props! { search, results }))
}

#[derive(Serialize)]
struct MoviePage {
    tmdb_id: u64,
    title: String,
    original_title: String,
    release_year: Option<i32>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    overview: String,
    tagline: String,
    runtime: Option<u32>,
    genres: Vec<String>,
    directors: Vec<String>,
    cast: Vec<CastMember>,
}

impl From<MovieDetails> for MoviePage {
    fn from(details: MovieDetails) -> Self {
        let release_year = details.release_year();
        let directors = details
            .credits
            .crew
            .into_iter()
            .filter(|member| member.job == "Director")
            .map(|member| member.name)
            .collect();

        MoviePage {
            tmdb_id: details.id,
            release_year,
            title: details.title,
            original_title: details.original_title,
            poster_path: details.poster_path,
            backdrop_path: details.backdrop_path,
            overview: details.overview,
            tagline: details.tagline,
            runtime: details.runtime,
            genres: details.genres.into_iter().map(|genre| genre.name).collect(),
            directors,
            cast: details.credits.cast.into_iter().take(10).collect(),
        }
    }
}

pub async fn show(auth: Auth<User>, Params(tmdb_id): Params<u64>) -> laravel::Result<Page> {
    let details = tmdb::movie_details(tmdb_id).await.map_err(not_found_on_tmdb)?;
    Movie::refresh_if_stale(&details).await?;
    let movie = MoviePage::from(details);
    let viewer = auth.user().await?;
    let my_rating = own_rating(viewer.as_ref(), tmdb_id).await?;
    let stats = RatingStats::of_movie(tmdb_id).await?;
    let ratings = ratings::latest(Rating::query().filter(Rating::of_movie(tmdb_id)), viewer.as_ref()).await?;

    Ok(inertia::render(
        "movies/Show",
        props! { movie, my_rating, stats, ratings },
    ))
}

#[derive(Serialize)]
struct RatingStats {
    average: Option<f64>,
    count: u64,
}

impl RatingStats {
    async fn of_movie(tmdb_id: u64) -> laravel::Result<Self> {
        let ratings = Rating::query().filter(Rating::of_movie(tmdb_id));

        Ok(RatingStats {
            average: ratings.clone().avg(Rating::score).await?,
            count: ratings.count().await?,
        })
    }
}

async fn own_rating(viewer: Option<&User>, tmdb_id: u64) -> laravel::Result<Option<Rating>> {
    let Some(user) = viewer else {
        return Ok(None);
    };

    Rating::query()
        .filter(Rating::user_id.eq(user.id) & Rating::of_movie(tmdb_id))
        .first()
        .await
}

pub fn not_found_on_tmdb(error: laravel::Error) -> laravel::Error {
    let is_missing = matches!(
        error.downcast_ref::<client::Error>(),
        Some(client::Error::Status(response)) if response.status() == 404
    );

    if is_missing { laravel::abort(404) } else { error }
}
