use laravel::prelude::*;

use crate::http::handlers::{graph, mcp_setup, notes, review};

pub fn routes(route: &mut Router) {
    route.get("/", notes::latest);
    route.get("/notes", notes::index);
    route.get("/inbox", notes::inbox);
    route.get("/notes/{note}", notes::show);
    route.get("/memory-inbox", review::memory_inbox);
    route.get("/trash", review::trash);
    route.get("/taste", review::taste);
    route.get("/graph", graph::graph);
    route.get("/mcp-setup", mcp_setup::mcp_setup);

    route.fallback(async || laravel::abort(404));
}
