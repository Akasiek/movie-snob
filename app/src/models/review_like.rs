use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Rating, User};

#[model]
pub struct ReviewLike {
    pub id: u64,
    pub user_id: u64,
    pub rating_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub rating: BelongsTo<Rating>,
}

#[factory(ReviewLike)]
pub struct ReviewLikeFactory;

impl ReviewLikeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ReviewLike> {
        create!(ReviewLike {
            user: User::factory(),
            rating: Rating::factory(),
        })
    }
}
