use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Note, Preference};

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
    let mut preferences = Preference::query()
        .filter(Preference::superseded_by.is_null())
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

    inertia::render("Taste/Index", props! { preferences => preferences })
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
    let Some(mut note) = Note::find(id).await? else {
        return Ok(Json(json!({ "ok": false, "error": "note not found" })));
    };

    let reviewed_at: Option<laravel::time::Timestamp> = Some(laravel::now().into());
    laravel::model::update!(note { reviewed_at }).await?;

    Ok(Json(json!({ "ok": true })))
}

pub async fn reject(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    let Some(mut note) = Note::find(id).await? else {
        return Ok(Json(json!({ "ok": false, "error": "note not found" })));
    };

    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let file = std::path::Path::new(&root).join(&note.path);
    let trashed = std::path::Path::new(&root).join(".trash").join(&note.path);
    if let Some(parent) = trashed.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if file.exists() {
        let _ = std::fs::rename(&file, &trashed);
    }

    let deleted_at: Option<laravel::time::Timestamp> = Some(laravel::now().into());
    laravel::model::update!(note { deleted_at }).await?;

    Ok(Json(json!({ "ok": true })))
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
