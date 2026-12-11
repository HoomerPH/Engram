use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Note, Observation, Tag};

fn vault_root() -> String {
    std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string())
}

fn note_content(note: &Note) -> String {
    std::fs::read_to_string(std::path::Path::new(&vault_root()).join(&note.path)).unwrap_or_default()
}

async fn context_of(note: &Note) -> (Vec<Note>, Vec<Note>, Vec<Tag>) {
    let backlink_ids: Vec<i64> = db::table("note_links")
        .filter(col("to_note_id").eq(note.id))
        .select(("from_note_id",))
        .get()
        .await
        .unwrap_or_default();
    let outgoing_ids: Vec<i64> = db::table("note_links")
        .filter(col("from_note_id").eq(note.id))
        .select(("to_note_id",))
        .get()
        .await
        .unwrap_or_default();
    let tag_ids: Vec<i64> = db::table("note_tags")
        .filter(col("note_id").eq(note.id))
        .select(("tag_id",))
        .get()
        .await
        .unwrap_or_default();

    let backlinks = if backlink_ids.is_empty() {
        Vec::new()
    } else {
        Note::query()
            .filter(Note::deleted_at.is_null())
            .filter(Note::id.is_in(backlink_ids))
            .get()
            .await
            .unwrap_or_default()
    };
    let outgoing = if outgoing_ids.is_empty() {
        Vec::new()
    } else {
        Note::query()
            .filter(Note::deleted_at.is_null())
            .filter(Note::id.is_in(outgoing_ids))
            .get()
            .await
            .unwrap_or_default()
    };
    let tags = if tag_ids.is_empty() {
        Vec::new()
    } else {
        Tag::query()
            .filter(Tag::id.is_in(tag_ids))
            .get()
            .await
            .unwrap_or_default()
    };

    (backlinks, outgoing, tags)
}

fn render_note(
    note: Note,
    content: String,
    backlinks: Vec<Note>,
    outgoing: Vec<Note>,
    tags: Vec<Tag>,
    memories: Vec<Observation>,
) -> Page {
    inertia::render(
        "Notes/Show",
        props! {
            note => note,
            content => content,
            backlinks => backlinks,
            outgoing => outgoing,
            tags => tags,
            memories => memories
        },
    )
}

async fn memories_of(note: &Note) -> Vec<Observation> {
    Observation::query()
        .filter(col("source_note_id").eq(note.id))
        .order_by(col("created_at").desc())
        .get()
        .await
        .unwrap_or_default()
}

pub async fn latest() -> Page {
    let note = Note::query()
        .filter(Note::deleted_at.is_null())
        .order_by(Note::updated_at.desc())
        .first()
        .await
        .ok()
        .flatten();
    match note {
        Some(note) => {
            let content = note_content(&note);
            let (backlinks, outgoing, tags) = context_of(&note).await;
            let memories = memories_of(&note).await;
            render_note(note, content, backlinks, outgoing, tags, memories)
        }
        None => inertia::render(
            "Notes/Show",
            props! {
                note => Option::<Note>::None,
                content => String::new(),
                backlinks => Vec::<Note>::new(),
                outgoing => Vec::<Note>::new(),
                tags => Vec::<Tag>::new(),
                memories => Vec::<Observation>::new()
            },
        ),
    }
}

pub async fn index() -> Page {
    let notes = Note::query()
        .filter(Note::deleted_at.is_null())
        .order_by(Note::updated_at.desc())
        .get()
        .await
        .unwrap_or_default();
    inertia::render("Notes/Index", props! { notes => notes, heading => "Notes" })
}

pub async fn inbox() -> Page {
    let notes = Note::query()
        .filter(Note::deleted_at.is_null())
        .filter(Note::path.starts_with("Inbox/"))
        .order_by(Note::updated_at.desc())
        .get()
        .await
        .unwrap_or_default();
    inertia::render("Notes/Index", props! { notes => notes, heading => "Inbox" })
}

pub async fn update(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let body: serde_json::Value = request.json()?;
    let content = body.get("content").and_then(|value| value.as_str()).unwrap_or_default();

    let Some(note) = Note::find(id).await? else {
        return Ok(Json(serde_json::json!({ "saved": false, "error": "note not found" })));
    };

    let file = std::path::Path::new(&vault_root()).join(&note.path);
    if let Err(error) = std::fs::write(&file, content) {
        return Ok(Json(serde_json::json!({ "saved": false, "error": error.to_string() })));
    }

    let _ = crate::vault::indexer::index_vault(std::path::Path::new(&vault_root())).await;

    Ok(Json(serde_json::json!({ "saved": true, "path": note.path })))
}

pub async fn list() -> laravel::Result<Json<serde_json::Value>> {
    let notes: Vec<Note> = Note::query()
        .filter(Note::deleted_at.is_null())
        .order_by(Note::updated_at.desc())
        .get()
        .await?;

    Ok(Json(serde_json::json!({ "notes": notes })))
}

pub async fn create(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let body: serde_json::Value = request.json()?;
    let title = body
        .get("title")
        .and_then(|value| value.as_str())
        .unwrap_or("Untitled note");
    let content = body.get("content").and_then(|value| value.as_str()).unwrap_or_default();
    let folder = body.get("folder").and_then(|value| value.as_str()).unwrap_or("Inbox");
    let root = vault_root();

    let path = crate::vault::notes::create(std::path::Path::new(&root), title, content, folder, "human").await?;
    let rel = path
        .strip_prefix(&root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/");
    let note = Note::query().filter(Note::path.eq(rel.as_str())).first().await?;

    Ok(Json(serde_json::json!({ "id": note.map(|note| note.id), "path": rel })))
}

pub async fn show(Params(id): Params<i64>) -> Page {
    let note = Note::find(id)
        .await
        .ok()
        .flatten()
        .filter(|note| note.deleted_at.is_none());
    match note {
        Some(note) => {
            let content = note_content(&note);
            let (backlinks, outgoing, tags) = context_of(&note).await;
            let memories = memories_of(&note).await;
            render_note(note, content, backlinks, outgoing, tags, memories)
        }
        None => inertia::render(
            "Notes/Show",
            props! {
                note => Option::<Note>::None,
                content => String::new(),
                backlinks => Vec::<Note>::new(),
                outgoing => Vec::<Note>::new(),
                tags => Vec::<Tag>::new(),
                memories => Vec::<Observation>::new()
            },
        ),
    }
}
