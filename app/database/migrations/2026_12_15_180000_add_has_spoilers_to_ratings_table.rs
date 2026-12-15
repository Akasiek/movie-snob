use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("ratings", |table| {
            table.boolean("has_spoilers").default(false);
        })
        .await
}
