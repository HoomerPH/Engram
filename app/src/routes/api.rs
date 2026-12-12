use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{export, mcp, notes, review};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/mcp", mcp::handle);
    route.get("/notes", notes::list);
    route.post("/notes", notes::create);
    route.patch("/notes/{note}", notes::update);
    route.post("/memory-inbox/{note}/approve", review::approve);
    route.post("/memory-inbox/{note}/reject", review::reject);
    route.post("/taste/{preference}/approve", review::taste_approve);
    route.post("/taste/{preference}/reject", review::taste_reject);
    route.post("/taste/{preference}/delete", review::taste_delete);
    route.post("/notes/{note}/trash", review::move_note_to_trash);
    route.post("/observations/{observation}/delete", review::remove_observation);
    route.get("/memory/export", export::json);
    route.post("/memory/export/vault", export::vault);
    route.post("/trash/{note}/restore", review::restore);
    route.post("/trash/{note}/purge", review::purge);
}
