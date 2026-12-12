use laravel::testing::prelude::*;

#[laravel::test]
async fn mcp_initializes_and_lists_tools(app: Application) {
    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "serverInfo": { "name": "engram" },
                "capabilities": { "tools": {} }
            }
        }));

    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "result": {
                "tools": [{ "name": "memory_search" }]
            }
        }));
}

#[laravel::test]
async fn mcp_taste_propose_creates_a_preference(app: Application) {
    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "taste_propose",
                "arguments": {
                    "rule": "Prefer serif display type for headings.",
                    "scope": "global",
                    "category": "typography"
                }
            }
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": { "isError": false } }));

    let preferences = app::models::Preference::query().get().await.unwrap();
    assert!(
        preferences.iter().any(|p| p.rule.contains("serif display")),
        "expected a preference from MCP taste_propose, got {preferences:?}"
    );
}

#[laravel::test]
async fn mcp_writes_and_searches_memory(app: Application) {
    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "memory_write",
                "arguments": {
                    "entities": [{
                        "name": "engram-test",
                        "type": "project",
                        "observations": ["Uses SQLite for the graph index."]
                    }]
                }
            }
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": { "isError": false } }));

    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "memory_search",
                "arguments": { "query": "engram-test" }
            }
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": { "isError": false } }));
}

#[laravel::test]
async fn mcp_taste_propose_starts_pending_and_approve_flows(app: Application) {
    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "taste_propose",
                "arguments": { "rule": "Prefer oak benches in parks.", "scope": "global", "category": "style" }
            }
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": { "isError": false } }));

    let preferences = app::models::Preference::query().get().await.unwrap();
    let proposed = preferences
        .iter()
        .find(|p| p.rule.contains("oak benches"))
        .expect("preference from MCP taste_propose");
    assert_eq!(proposed.status, "pending");
    let id = proposed.id;

    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": { "name": "taste_approve", "arguments": { "id": id } }
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": { "isError": false } }));

    let reloaded = app::models::Preference::find(id).await.unwrap().unwrap();
    assert_eq!(reloaded.status, "approved");
}

#[laravel::test]
async fn mcp_inbox_review_approves_agent_note(app: Application) {
    let note = laravel::model::create!(app::models::Note {
        path: "Inbox/mcp-review-note.md".to_string(),
        title: "MCP review note".to_string(),
        content_hash: None,
        source: "agent".to_string(),
        reviewed_at: None,
        deleted_at: None
    })
    .await
    .unwrap();

    app.post("/api/mcp")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 8,
            "method": "tools/call",
            "params": { "name": "inbox_review", "arguments": { "id": note.id, "action": "approve" } }
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": { "isError": false } }));

    let reloaded = app::models::Note::find(note.id).await.unwrap().unwrap();
    assert!(reloaded.reviewed_at.is_some());
}
