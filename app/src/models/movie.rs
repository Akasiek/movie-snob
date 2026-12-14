use laravel::model::{Faker, IntoCreate, create, factory, model, row};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};

use crate::services::tmdb::MovieDetails;

#[model]
pub struct Movie {
    pub id: u64,
    pub tmdb_id: u64,
    pub title: String,
    pub original_title: String,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub synced_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Movie {
    pub async fn sync(details: &MovieDetails) -> laravel::Result<()> {
        let snapshot = row!(Movie {
            tmdb_id: details.id,
            title: &details.title,
            original_title: &details.original_title,
            release_year: details.release_year(),
            poster_path: &details.poster_path,
            synced_at: laravel::now(),
        });

        Movie::upsert(
            [snapshot],
            [Movie::tmdb_id],
            (
                Movie::title,
                Movie::original_title,
                Movie::release_year,
                Movie::poster_path,
                Movie::synced_at,
            ),
        )
        .await?;

        Ok(())
    }

    pub async fn refresh_if_stale(details: &MovieDetails) -> laravel::Result<()> {
        let stale = Movie::tmdb_id.eq(details.id) & Movie::synced_at.lt(laravel::now().minus(7.days()));

        if Movie::query().filter(stale).exists().await? {
            Movie::sync(details).await?;
        }

        Ok(())
    }
}

#[factory(Movie)]
pub struct MovieFactory;

impl MovieFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Movie> {
        create!(Movie {
            tmdb_id: fake.number(1..10_000_000u64),
            title: fake.words(3),
            original_title: fake.words(3),
            release_year: Some(1999),
            poster_path: None::<String>,
            synced_at: laravel::now(),
        })
    }
}
