use app::http::handlers::review::{TrashOutcome, delete_observation, trash_note_in};
use app::models::{Embedding, Entity, Note, Observation};
use laravel::testing::prelude::*;

#[laravel::test]
async fn agent_notes_appear_in_the_memory_inbox_and_can_be_approved(app: Application) {
    let note = laravel::model::create!(Note {
        path: "Inbox/agent-note.md".to_string(),
        title: "Agent note".to_string(),
        content_hash: None,
        source: "agent".to_string(),
        reviewed_at: None,

        deleted_at: None
    })
    .await
    .unwrap();

    app.get("/memory-inbox").await.assert_ok();

    app.post(&format!("/api/memory-inbox/{}/approve", note.id))
        .await
        .assert_ok();

    let reloaded = Note::find(note.id).await.unwrap().unwrap();
    assert!(reloaded.reviewed_at.is_some());
}

#[laravel::test]
async fn trash_note_moves_file_and_is_idempotent(app: Application) {
    let _ = app;
    let dir = std::env::temp_dir().join(format!("engram-trash-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Inbox")).unwrap();
    std::fs::write(dir.join("Inbox/trash-me.md"), "# Trash me\n").unwrap();
    let note = laravel::model::create!(Note {
        path: "Inbox/trash-me.md".to_string(),
        title: "Trash me".to_string(),
        content_hash: None,
        source: "agent".to_string(),
        reviewed_at: None,
        deleted_at: None
    })
    .await
    .unwrap();

    match trash_note_in(&dir, note.id).await.unwrap() {
        TrashOutcome::Trashed(_) => {}
        _ => panic!("expected Trashed"),
    }
    assert!(!dir.join("Inbox/trash-me.md").exists());
    assert!(dir.join(".trash/Inbox/trash-me.md").exists());
    assert!(Note::find(note.id).await.unwrap().unwrap().deleted_at.is_some());

    match trash_note_in(&dir, note.id).await.unwrap() {
        TrashOutcome::AlreadyTrashed(_) => {}
        _ => panic!("expected AlreadyTrashed"),
    }

    std::fs::remove_dir_all(&dir).ok();
}

#[laravel::test]
async fn delete_observation_cleans_embeddings_and_empty_entity(app: Application) {
    let _ = app;
    let entity = laravel::model::create!(Entity {
        name: "engram-delete-test".to_string(),
        entity_type: "project".to_string()
    })
    .await
    .unwrap();
    let mut observation_ids = Vec::new();
    for content in ["First fact.", "Second fact."] {
        let observation = laravel::model::create!(Observation {
            entity_id: entity.id,
            content: content.to_string(),
            source_note_id: None,
            source_session_id: None
        })
        .await
        .unwrap();
        observation_ids.push(observation.id);
        laravel::model::create!(Embedding {
            owner_type: "observation".to_string(),
            owner_id: observation.id,
            model: "test-model".to_string(),
            dim: 1,
            vector: vec![0u8; 4]
        })
        .await
        .unwrap();
    }
    laravel::model::create!(Embedding {
        owner_type: "entity".to_string(),
        owner_id: entity.id,
        model: "test-model".to_string(),
        dim: 1,
        vector: vec![0u8; 4]
    })
    .await
    .unwrap();

    let deleted = delete_observation(observation_ids[0]).await.unwrap().unwrap();
    assert_eq!(deleted.entity_name, "engram-delete-test");
    assert!(Observation::find(observation_ids[0]).await.unwrap().is_none());
    assert!(Entity::find(entity.id).await.unwrap().is_some());
    assert_eq!(
        Embedding::query()
            .filter(Embedding::owner_type.eq("observation") & Embedding::owner_id.eq(observation_ids[0]))
            .count()
            .await
            .unwrap(),
        0
    );

    delete_observation(observation_ids[1]).await.unwrap().unwrap();
    assert!(
        Entity::find(entity.id).await.unwrap().is_none(),
        "empty entity should be removed"
    );
    assert_eq!(
        Embedding::query()
            .filter(Embedding::owner_type.eq("entity"))
            .count()
            .await
            .unwrap(),
        0
    );
}
