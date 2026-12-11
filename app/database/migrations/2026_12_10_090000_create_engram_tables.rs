use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("entities", |table| {
            table.id();
            table.string("name").unique();
            table.string("type").default("entity");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("notes", |table| {
            table.id();
            table.string("path").unique();
            table.string("title");
            table.string("content_hash").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("observations", |table| {
            table.id();
            table.foreign_id("entity_id").constrained().cascade_on_delete();
            table.text("content");
            table.foreign_id("source_note_id").nullable().references("notes").null_on_delete();
            table.string("source_session_id").nullable();
            table.timestamp("created_at").use_current();
            table.index(["entity_id"]);
        })
        .await?;

    tx.schema()
        .create("relations", |table| {
            table.id();
            table.foreign_id("from_id").references("entities").cascade_on_delete();
            table.foreign_id("to_id").references("entities").cascade_on_delete();
            table.string("type");
            table.float("weight").default(1.0);
            table.timestamp("created_at").use_current();
            table.unique(["from_id", "to_id", "type"]);
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("note_tags", |table| {
            table.foreign_id("note_id").references("notes").cascade_on_delete();
            table.foreign_id("tag_id").references("tags").cascade_on_delete();
            table.primary(["note_id", "tag_id"]);
        })
        .await?;

    tx.schema()
        .create("note_links", |table| {
            table.foreign_id("from_note_id").references("notes").cascade_on_delete();
            table.foreign_id("to_note_id").references("notes").cascade_on_delete();
            table.string("link_text").default("");
            table.primary(["from_note_id", "to_note_id", "link_text"]);
            table.index("to_note_id");
        })
        .await?;

    tx.schema()
        .create("episodes", |table| {
            table.id();
            table.string("session_id").nullable();
            table.text("summary");
            table.timestamp("started_at").nullable();
            table.timestamp("ended_at").nullable();
            table.timestamp("created_at").use_current();
        })
        .await?;

    tx.schema()
        .create("taste_events", |table| {
            table.id();
            table.string("kind");
            table.text("payload");
            table.timestamp("created_at").use_current();
            table.index(["kind", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("preferences", |table| {
            table.id();
            table.text("rule");
            table.string("scope").default("global");
            table.string("category").default("general");
            table.float("confidence").default(0.5);
            table.text("evidence").nullable();
            table.boolean("pinned").default(false);
            table.foreign_id("superseded_by").nullable().references("preferences").null_on_delete();
            table.timestamp("last_reinforced").nullable();
            table.timestamp("created_at").use_current();
            table.index(["scope", "category"]);
        })
        .await
}
