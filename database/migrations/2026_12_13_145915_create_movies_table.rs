use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("movies", |table| {
            table.id();
            table.big_integer("tmdb_id").unique();
            table.string("title");
            table.string("original_title");
            table.integer("release_year").nullable();
            table.string("poster_path").nullable();
            table.timestamp("synced_at");
            table.timestamps();
        })
        .await
}
