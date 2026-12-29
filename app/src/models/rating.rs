use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, Relation, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Movie, ReviewComment, ReviewLike, User};

#[model]
pub struct Rating {
    pub id: u64,
    pub user_id: u64,
    pub movie_id: u64,
    pub score: i16,
    pub review: Option<String>,
    pub has_spoilers: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub movie: BelongsTo<Movie>,
    #[has_many]
    pub likes: HasMany<ReviewLike>,
    #[has_many]
    pub comments: HasMany<ReviewComment>,
}

impl Rating {
    pub fn of_movie(tmdb_id: u64) -> Condition {
        Rating::movie.exists_where(Movie::tmdb_id.eq(tmdb_id))
    }
}

pub struct RatingPolicy;

#[policy]
impl RatingPolicy {
    pub fn delete(user: &User, rating: &Rating) -> bool {
        user.is_admin || user.id == rating.user_id
    }
}

#[factory(Rating)]
pub struct RatingFactory;

impl RatingFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Rating> {
        create!(Rating {
            user: User::factory(),
            movie: Movie::factory(),
            score: fake.number(1..=10i16),
            review: Some(fake.paragraph()),
            has_spoilers: false,
        })
    }
}
