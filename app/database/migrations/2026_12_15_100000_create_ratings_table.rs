use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ratings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("movie_id").constrained().cascade_on_delete();
            table.small_integer("score");
            table.text("review").nullable();
            table.timestamps();

            table.unique(["user_id", "movie_id"]);
            table.index(["movie_id"]);
            table.check("ratings_score_check", col("score").ge(1) & col("score").le(10));
        })
        .await
}
