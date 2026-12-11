use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("notes", |table| {
            table.timestamp("deleted_at").nullable();
        })
        .await
}
