use app::exporter;
use app::models::{Entity, Observation};
use laravel::testing::prelude::*;

#[laravel::test]
async fn json_export_contains_written_memory(app: Application) {
    let _ = app;
    let entity = laravel::model::create!(Entity {
        name: "export-test".to_string(),
        entity_type: "project".to_string()
    })
    .await
    .unwrap();
    laravel::model::create!(Observation {
        entity_id: entity.id,
        content: "Exported fact.".to_string(),
        source_note_id: None,
        source_session_id: None
    })
    .await
    .unwrap();

    let value = exporter::json(None).await.unwrap();
    let text = serde_json::to_string(&value).unwrap();
    assert!(text.contains("export-test"));
    assert!(text.contains("Exported fact."));
}

#[laravel::test]
async fn markdown_export_writes_entity_notes(app: Application) {
    let _ = app;
    let dir = std::env::temp_dir().join(format!("engram-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    laravel::model::create!(Entity {
        name: "markdown-test".to_string(),
        entity_type: "project".to_string()
    })
    .await
    .unwrap();

    let files = exporter::markdown(&dir).await.unwrap();

    assert!(files.iter().any(|file| file.contains("markdown-test")));
    assert!(dir.join("Exports").join("digest.md").exists());
    std::fs::remove_dir_all(dir).ok();
}
