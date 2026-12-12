use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{Entity, Note, Observation, Preference};
use crate::taste;
use crate::vault::indexer;

/// Seed a small demo: vault notes, memories and taste.
#[command("demo:seed")]
async fn demo_seed(console: &mut Console) {
    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let vault = std::path::Path::new(&root);

    let inbox = vault.join("Inbox");
    std::fs::create_dir_all(&inbox).ok();
    let note = inbox.join("agent-demo-note.md");
    if !note.exists() {
        std::fs::write(
            &note,
            "---\ntitle: Demo: agent-written note\ntags: [demo]\nsource: agent\n---\n\nThis note was written by the agent and is waiting in the Memory Inbox.\n\nIt links to [[projects/Engram]].\n",
        )
        .ok();
    }

    let existing = Entity::query()
        .filter(Entity::name.eq("engram-demo"))
        .first()
        .await
        .ok()
        .flatten();
    if existing.is_none() {
        if let Ok(entity) = create!(Entity {
            name: "engram-demo".to_string(),
            entity_type: "project".to_string()
        })
        .await
        {
            for fact in [
                "Engram is a local-first memory substrate for agents and humans.",
                "The notepad UI is built with Inertia React and Tailwind CSS.",
                "Taste is learned from corrections, not from static rules.",
            ] {
                create!(Observation {
                    entity_id: entity.id,
                    content: fact.to_string(),
                    source_note_id: None,
                    source_session_id: None
                })
                .await
                .ok();
            }
        }
    }

    if Preference::query().count().await.unwrap_or(0) == 0 {
        taste::propose_approved(
            "Prefer named exports over default exports.",
            "global",
            "naming",
            Some("demo"),
        )
        .await
        .ok();
        taste::propose(
            "Keep request handlers lean and resource-oriented.",
            "project:engram",
            "architecture",
            Some("demo"),
        )
        .await
        .ok();
    }

    match indexer::index_vault(vault).await {
        Ok(result) => {
            console.success(format!(
                "Seeded demo: {} notes, {} links, {} tags indexed",
                result.notes, result.links, result.tags
            ));
            let unreviewed = Note::query()
                .filter(Note::source.eq("agent") & Note::reviewed_at.is_null())
                .count()
                .await
                .unwrap_or(0);
            console.line(format!("Unreviewed agent notes: {unreviewed}"));
        }
        Err(error) => console.error(format!("Seed indexing failed: {error}")),
    }
}
