use laravel::auth::policy;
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

pub struct ReviewCommentPolicy;

#[policy]
impl ReviewCommentPolicy {
    pub fn update(user: &User, comment: &ReviewComment) -> bool {
        user.id == comment.user_id
    }

    pub fn delete(user: &User, comment: &ReviewComment) -> bool {
        user.is_admin || user.id == comment.user_id
    }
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
