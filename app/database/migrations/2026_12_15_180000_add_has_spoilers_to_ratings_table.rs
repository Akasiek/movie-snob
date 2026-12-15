use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("ratings", |table| {
            table.boolean("has_spoilers").default(false);
        })
        .await
}
