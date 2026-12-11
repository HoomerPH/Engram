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
