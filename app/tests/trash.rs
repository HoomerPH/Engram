use app::models::Note;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_rejected_note_goes_to_trash_and_restores(app: Application) {
    let dir = std::env::temp_dir().join(format!("engram-trash-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Inbox")).unwrap();
    std::fs::write(dir.join("Inbox").join("trash-me.md"), "# Trash me").unwrap();
    unsafe { std::env::set_var("VAULT_PATH", dir.to_string_lossy().to_string()) };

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

    app.get("/trash").await.assert_ok();
    app.post(&format!("/api/memory-inbox/{}/reject", note.id))
        .await
        .assert_ok();

    let trashed = Note::find(note.id).await.unwrap().unwrap();
    assert!(trashed.deleted_at.is_some());
    assert!(!dir.join("Inbox").join("trash-me.md").exists());

    app.post(&format!("/api/trash/{}/restore", note.id)).await.assert_ok();

    let restored = Note::find(note.id).await.unwrap().unwrap();
    assert!(restored.deleted_at.is_none());
    assert!(dir.join("Inbox").join("trash-me.md").exists());

    std::fs::remove_dir_all(dir).ok();
}
