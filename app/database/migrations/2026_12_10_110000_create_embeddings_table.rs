use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("embeddings", |table| {
            table.id();
            table.string("owner_type");
            table.foreign_id("owner_id");
            table.string("model");
            table.integer("dim");
            table.binary("vector");
            table.timestamp("created_at").use_current();
            table.unique(["owner_type", "owner_id", "model"]);
        })
        .await
}
