use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Entity, Note, Observation, Preference};

/// Outcome of trashing a note (shared by inbox reject, the note
/// page Delete button, and the MCP note_delete tool).
pub enum TrashOutcome {
    Trashed(Note),
    AlreadyTrashed(Note),
    NotFound,
}

/// Approve an agent-written note (sets reviewed_at).
pub async fn approve_note(id: i64) -> laravel::Result<Option<Note>> {
    let Some(mut note) = Note::find(id).await? else {
        return Ok(None);
    };
    let reviewed_at: Option<laravel::time::Timestamp> = Some(laravel::now().into());
    laravel::model::update!(note { reviewed_at }).await?;
    Ok(Some(note))
}

/// Soft-delete a note to Trash: move its file under vault/.trash and
/// stamp deleted_at. Idempotent for already-trashed notes.
pub async fn trash_note(id: i64) -> laravel::Result<TrashOutcome> {
    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    trash_note_in(std::path::Path::new(&root), id).await
}

pub async fn trash_note_in(root: &std::path::Path, id: i64) -> laravel::Result<TrashOutcome> {
    let Some(mut note) = Note::find(id).await? else {
        return Ok(TrashOutcome::NotFound);
    };
    if note.deleted_at.is_some() {
        return Ok(TrashOutcome::AlreadyTrashed(note));
    }
    let file = root.join(&note.path);
    let trashed = root.join(".trash").join(&note.path);
    if let Some(parent) = trashed.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if file.exists() {
        let _ = std::fs::rename(&file, &trashed);
    }
    let deleted_at: Option<laravel::time::Timestamp> = Some(laravel::now().into());
    laravel::model::update!(note { deleted_at }).await?;
    Ok(TrashOutcome::Trashed(note))
}

pub async fn delete_embeddings(owner_type: &str, owner_id: i64) -> laravel::Result<()> {
    db::table("embeddings")
        .filter(col("owner_type").eq(owner_type))
        .filter(col("owner_id").eq(owner_id))
        .delete()
        .await?;
    Ok(())
}

pub struct DeletedObservation {
    pub entity_name: String,
    pub content: String,
}

/// Hard-delete one observation (and its embeddings). When it was the
/// entity's last observation, the empty entity is removed too.
pub async fn delete_observation(id: i64) -> laravel::Result<Option<DeletedObservation>> {
    let Some(observation) = Observation::find(id).await? else {
        return Ok(None);
    };
    let entity_id = observation.entity_id;
    let entity = Entity::find(entity_id).await?;
    let entity_name = entity.as_ref().map(|e| e.name.clone()).unwrap_or_default();
    let content = observation.content.clone();
    delete_embeddings("observation", id).await?;
    observation.delete().await?;
    let remaining = Observation::query()
        .filter(Observation::entity_id.eq(entity_id))
        .count()
        .await
        .unwrap_or(0);
    if remaining == 0 {
        if let Some(entity) = entity {
            delete_embeddings("entity", entity.id).await?;
            entity.delete().await?;
        }
    }
    Ok(Some(DeletedObservation { entity_name, content }))
}

pub async fn memory_inbox() -> Page {
    let notes = Note::query()
        .filter(Note::deleted_at.is_null())
        .filter(Note::source.eq("agent") & Note::reviewed_at.is_null())
        .order_by(Note::updated_at.desc())
        .get()
        .await
        .unwrap_or_default();

    inertia::render("MemoryInbox/Index", props! { notes => notes })
}

pub async fn taste() -> Page {
    let pending = Preference::query()
        .filter(Preference::superseded_by.is_null() & Preference::status.eq("pending"))
        .order_by(Preference::confidence.desc())
        .get()
        .await
        .unwrap_or_default();
    let mut preferences = Preference::query()
        .filter(Preference::superseded_by.is_null() & Preference::status.eq("approved"))
        .order_by(Preference::confidence.desc())
        .get()
        .await
        .unwrap_or_default();
    preferences.sort_by(|a, b| {
        b.pinned.cmp(&a.pinned).then_with(|| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    let rejected = Preference::query()
        .filter(Preference::superseded_by.is_null() & Preference::status.eq("rejected"))
        .order_by(Preference::confidence.desc())
        .get()
        .await
        .unwrap_or_default();

    inertia::render(
        "Taste/Index",
        props! { pending => pending, preferences => preferences, rejected => rejected },
    )
}

pub async fn trash() -> Page {
    let notes = Note::query()
        .filter(Note::deleted_at.is_not_null())
        .order_by(Note::deleted_at.desc())
        .get()
        .await
        .unwrap_or_default();

    inertia::render("Trash/Index", props! { notes => notes })
}

pub async fn approve(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match approve_note(id).await? {
        Some(_) => Ok(Json(json!({ "ok": true }))),
        None => Ok(Json(json!({ "ok": false, "error": "note not found" }))),
    }
}

pub async fn reject(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match trash_note(id).await? {
        TrashOutcome::NotFound => Ok(Json(json!({ "ok": false, "error": "note not found" }))),
        _ => Ok(Json(json!({ "ok": true }))),
    }
}

pub async fn taste_approve(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match crate::taste::approve(id).await? {
        Some((from, _rule)) => Ok(Json(json!({ "ok": true, "status": "approved", "from": from }))),
        None => Ok(Json(json!({ "ok": false, "error": "preference not found" }))),
    }
}

pub async fn taste_reject(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match crate::taste::reject(id).await? {
        Some((from, _rule)) => Ok(Json(json!({ "ok": true, "status": "rejected", "from": from }))),
        None => Ok(Json(json!({ "ok": false, "error": "preference not found" }))),
    }
}

pub async fn taste_delete(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match crate::taste::delete(id).await? {
        Some(rule) => Ok(Json(json!({ "ok": true, "rule": rule }))),
        None => Ok(Json(json!({ "ok": false, "error": "preference not found" }))),
    }
}

pub async fn move_note_to_trash(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match trash_note(id).await? {
        TrashOutcome::Trashed(note) => Ok(Json(json!({ "ok": true, "already": false, "title": note.title }))),
        TrashOutcome::AlreadyTrashed(note) => Ok(Json(json!({ "ok": true, "already": true, "title": note.title }))),
        TrashOutcome::NotFound => Ok(Json(json!({ "ok": false, "error": "note not found" }))),
    }
}

pub async fn remove_observation(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    match delete_observation(id).await? {
        Some(deleted) => Ok(Json(
            json!({ "ok": true, "entity": deleted.entity_name, "content": deleted.content }),
        )),
        None => Ok(Json(json!({ "ok": false, "error": "observation not found" }))),
    }
}

pub async fn restore(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    let Some(mut note) = Note::find(id).await? else {
        return Ok(Json(json!({ "ok": false, "error": "note not found" })));
    };

    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let trashed = std::path::Path::new(&root).join(".trash").join(&note.path);
    let target = std::path::Path::new(&root).join(&note.path);
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if trashed.exists() {
        let _ = std::fs::rename(&trashed, &target);
    }

    let deleted_at: Option<laravel::time::Timestamp> = None;
    laravel::model::update!(note { deleted_at }).await?;

    Ok(Json(json!({ "ok": true })))
}

pub async fn purge(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    let Some(note) = Note::find(id).await? else {
        return Ok(Json(json!({ "ok": false, "error": "note not found" })));
    };

    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let trashed = std::path::Path::new(&root).join(".trash").join(&note.path);
    let _ = std::fs::remove_file(&trashed);
    note.delete().await?;

    Ok(Json(json!({ "ok": true })))
}
