use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{export, mcp, mcp_setup, notes, review};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/mcp", mcp::handle);
    route.post("/settings/endpoint", mcp_setup::update_endpoint);
    route.get("/notes", notes::list);
    route.post("/notes", notes::create);
    route.patch("/notes/{note}", notes::update);
    route.post("/memory-inbox/{note}/approve", review::approve);
    route.post("/memory-inbox/{note}/reject", review::reject);
    route.get("/memory/export", export::json);
    route.post("/memory/export/vault", export::vault);
    route.post("/trash/{note}/restore", review::restore);
    route.post("/trash/{note}/purge", review::purge);
}
