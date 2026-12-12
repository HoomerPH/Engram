use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("preferences", |table| {
            table.string("status").default("approved");
            table.timestamp("reviewed_at").nullable();
        })
        .await
}
