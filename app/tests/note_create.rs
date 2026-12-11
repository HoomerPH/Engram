use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_creates_a_note_in_the_vault(app: Application) {
    let dir = std::env::temp_dir().join(format!("engram-create-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Inbox")).unwrap();
    unsafe { std::env::set_var("VAULT_PATH", dir.to_string_lossy().to_string()) };

    app.post("/api/notes")
        .json(json!({ "title": "Palette note", "content": "Created from the UI." }))
        .await
        .assert_ok()
        .assert_json(json!({ "path": "Inbox/palette-note.md" }));

    assert!(dir.join("Inbox").join("palette-note.md").exists());

    std::fs::remove_dir_all(dir).ok();
}
