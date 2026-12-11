use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("notes", |table| {
            table.string("source").default("human");
            table.timestamp("reviewed_at").nullable();
        })
        .await
}
