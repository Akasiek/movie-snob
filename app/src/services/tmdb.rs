use laravel::cache;
use laravel::http::client::{self, PendingRequest};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::Tmdb;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub page: u32,
    pub total_pages: u32,
    pub total_results: u32,
    pub results: Vec<MovieSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieSummary {
    pub id: u64,
    pub title: String,
    pub original_title: String,
    #[serde(default)]
    pub release_date: String,
    pub poster_path: Option<String>,
    #[serde(default)]
    pub overview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieDetails {
    pub id: u64,
    pub title: String,
    pub original_title: String,
    #[serde(default)]
    pub release_date: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    #[serde(default)]
    pub overview: String,
    #[serde(default)]
    pub tagline: String,
    pub runtime: Option<u32>,
    #[serde(default)]
    pub genres: Vec<Genre>,
    #[serde(default)]
    pub credits: Credits,
}

impl MovieDetails {
    /// TMDB sends an empty string for movies without a known release date.
    pub fn release_year(&self) -> Option<i32> {
        self.release_date.get(..4)?.parse().ok()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Genre {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Credits {
    #[serde(default)]
    pub cast: Vec<CastMember>,
    #[serde(default)]
    pub crew: Vec<CrewMember>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CastMember {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub character: String,
    pub profile_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewMember {
    pub id: u64,
    pub name: String,
    pub job: String,
}

// shortcut: the raw query is part of the cache key, so callers must cap its length (see #6).
pub async fn search_movies(query: &str, page: u32) -> laravel::Result<SearchResults> {
    let query = query.trim().to_lowercase();
    let key = format!("tmdb:search:{page}:{query}");

    cache::remember(&key, 1.hour(), async || {
        let page = page.to_string();
        let results = tmdb()
            .get("/search/movie")
            .query([
                ("query", query.as_str()),
                ("page", page.as_str()),
                ("include_adult", "false"),
            ])
            .await?
            .json()?;

        Ok(results)
    })
    .await
}

pub async fn trending_movies() -> laravel::Result<Vec<MovieSummary>> {
    cache::remember("tmdb:trending:week", 6.hours(), async || {
        let trending: SearchResults = tmdb().get("/trending/movie/week").await?.json()?;

        Ok(trending.results)
    })
    .await
}

pub async fn movie_details(tmdb_id: u64) -> laravel::Result<MovieDetails> {
    cache::remember(&format!("tmdb:movie:{tmdb_id}"), 1.day(), async || {
        let details = tmdb()
            .get("/movie/{id}")
            .url_parameters([("id", tmdb_id)])
            .query([("append_to_response", "credits")])
            .await?
            .json()?;

        Ok(details)
    })
    .await
}

fn tmdb() -> PendingRequest {
    let token = laravel::config().section::<Tmdb>().token.clone();

    client::base_url("https://api.themoviedb.org/3")
        .token(token)
        .accept_json()
        .query([("language", "en-US")])
        .timeout(5.seconds())
        .ensure_successful()
}
