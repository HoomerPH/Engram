use laravel::testing::prelude::*;

#[laravel::test]
async fn the_notes_index_renders(app: Application) {
    laravel::model::create!(app::models::Note {
        path: "Inbox/seeded.md".to_string(),
        title: "Seeded".to_string(),
        content_hash: None,
        reviewed_at: None
    })
    .await
    .unwrap();

    app.get("/notes").await.assert_ok();
}

#[laravel::test]
async fn the_root_renders_with_an_empty_vault(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_inbox_renders(app: Application) {
    app.get("/inbox").await.assert_ok();
}

#[laravel::test]
async fn the_memory_inbox_renders(app: Application) {
    app.get("/memory-inbox").await.assert_ok();
}

#[laravel::test]
async fn a_note_can_be_saved_through_the_api(app: Application) {
    let dir = std::env::temp_dir().join(format!("engram-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("note.md"), "# Old").unwrap();
    // The handler reads VAULT_PATH at request time; this test binary is the only one using it.
    unsafe { std::env::set_var("VAULT_PATH", dir.to_string_lossy().to_string()) };

    let note = laravel::model::create!(app::models::Note {
        path: "note.md".to_string(),
        title: "Note".to_string(),
        content_hash: None,
        reviewed_at: None
    })
    .await
    .unwrap();

    app.patch(&format!("/api/notes/{}", note.id))
        .json(json!({ "content": "# New" }))
        .await
        .assert_ok();

    assert_eq!(std::fs::read_to_string(dir.join("note.md")).unwrap(), "# New");

    std::fs::remove_dir_all(dir).ok();
}
