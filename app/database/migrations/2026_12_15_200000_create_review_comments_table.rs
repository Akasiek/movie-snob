use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_comments", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("rating_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["rating_id"]);
        })
        .await
}
