use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Rating, User};

#[model]
pub struct ReviewComment {
    pub id: u64,
    pub user_id: u64,
    pub rating_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub rating: BelongsTo<Rating>,
}

#[factory(ReviewComment)]
pub struct ReviewCommentFactory;

impl ReviewCommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ReviewComment> {
        create!(ReviewComment {
            user: User::factory(),
            rating: Rating::factory(),
            body: fake.sentence(),
        })
    }
}
