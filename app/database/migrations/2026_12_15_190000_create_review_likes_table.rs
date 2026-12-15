use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_likes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("rating_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "rating_id"]);
        })
        .await
}
