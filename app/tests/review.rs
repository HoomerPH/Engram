use app::models::Note;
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
