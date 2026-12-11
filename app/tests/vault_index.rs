use app::vault::indexer::index_vault;
use laravel::testing::prelude::*;

#[laravel::test]
async fn indexes_notes_links_and_tags(app: Application) {
    let _ = app;
    let dir = std::env::temp_dir().join(format!("engram-vault-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("projects")).unwrap();
    std::fs::write(
        dir.join("welcome.md"),
        "---\ntitle: Welcome\ntags: [meta]\n---\n# Welcome\n\nSee [[projects/engram]] and #demo\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("projects").join("engram.md"),
        "# Engram\n\nBack to [[welcome]]\n",
    )
    .unwrap();

    let result = index_vault(&dir).await.unwrap();

    assert_eq!(result.notes, 2);
    assert_eq!(result.links, 2);
    assert_eq!(result.tags, 2);

    std::fs::remove_dir_all(dir).ok();
}
