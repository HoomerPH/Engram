use app::http::handlers::graph::build_graph;
use app::models::Note;
use laravel::testing::prelude::*;

async fn make_note(path: &str, title: &str, deleted: bool) -> Note {
    let deleted_at: Option<laravel::time::Timestamp> = if deleted { Some(laravel::now().into()) } else { None };
    laravel::model::create!(Note {
        path: path.to_string(),
        title: title.to_string(),
        content_hash: None,
        source: "human".to_string(),
        reviewed_at: None,
        deleted_at
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn graph_payload_excludes_trash_edges_and_marks_orphans(app: Application) {
    let _ = app;
    let a = make_note("a.md", "Alpha", false).await;
    let b = make_note("b.md", "Beta", false).await;
    let c = make_note("c.md", "Lonely", false).await;
    let trashed = make_note("d.md", "Dead", true).await;

    let (nodes, edges) = build_graph(
        &[a.clone(), b.clone(), c],
        &[
            (a.id, b.id),
            (b.id, a.id),
            (a.id, b.id),       // duplicate
            (a.id, a.id),       // self-link
            (a.id, trashed.id), // trashed endpoint not in live set
            (a.id, 999_999),    // missing endpoint
        ],
    );

    let edges = edges.as_array().unwrap();
    assert_eq!(edges.len(), 2, "expected 2 unique live edges, got {edges:?}");

    let nodes = nodes.as_array().unwrap();
    assert_eq!(nodes.len(), 3);
    let by_title: std::collections::HashMap<&str, &serde_json::Value> = nodes
        .iter()
        .map(|node| (node["title"].as_str().unwrap(), node))
        .collect();
    assert_eq!(by_title["Alpha"]["degree"], 2);
    assert_eq!(by_title["Alpha"]["orphan"], false);
    assert_eq!(by_title["Beta"]["degree"], 2);
    assert_eq!(by_title["Lonely"]["degree"], 0);
    assert_eq!(by_title["Lonely"]["orphan"], true);
}

#[laravel::test]
async fn graph_page_renders(app: Application) {
    app.get("/graph").await.assert_ok();
}
