use std::collections::{HashMap, HashSet};
use std::path::Path;

use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::models::Note;

fn vault_root() -> String {
    std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string())
}

/// Build the note-graph payload from live notes and raw link pairs.
///
/// Edges pointing at notes outside the live set (trashed or missing),
/// self-links, and duplicates are dropped; degree counts unique
/// incoming + outgoing links; a note with degree zero is an orphan.
pub fn build_graph(notes: &[Note], links: &[(i64, i64)]) -> (Value, Value) {
    let live: HashSet<i64> = notes.iter().map(|note| note.id).collect();
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    let mut edges: Vec<Value> = Vec::new();
    let mut degree: HashMap<i64, usize> = HashMap::new();

    for &(from, to) in links {
        if from == to || !live.contains(&from) || !live.contains(&to) {
            continue;
        }
        if !seen.insert((from, to)) {
            continue;
        }
        *degree.entry(from).or_insert(0) += 1;
        *degree.entry(to).or_insert(0) += 1;
        edges.push(json!({ "from": from, "to": to }));
    }

    let nodes: Vec<Value> = notes
        .iter()
        .map(|note| {
            let degree = degree.get(&note.id).copied().unwrap_or(0);
            json!({
                "id": note.id,
                "title": note.title,
                "path": note.path,
                "degree": degree,
                "orphan": degree == 0,
            })
        })
        .collect();

    (json!(nodes), json!(edges))
}

pub async fn graph() -> Page {
    let root = vault_root();
    // Reindex on load so the graph reflects the vault as it is now,
    // including files edited outside Engram. On failure, fall back to
    // the previously indexed links rather than rendering nothing.
    if let Err(error) = crate::vault::indexer::index_vault(Path::new(&root)).await {
        eprintln!("graph: vault reindex failed, showing last indexed links: {error}");
    }

    let notes: Vec<Note> = Note::query()
        .filter(Note::deleted_at.is_null())
        .order_by("title")
        .get()
        .await
        .unwrap_or_default();

    let mut links: Vec<(i64, i64)> = Vec::new();
    for note in &notes {
        let outgoing: Vec<i64> = db::table("note_links")
            .filter(col("from_note_id").eq(note.id))
            .select(("to_note_id",))
            .get()
            .await
            .unwrap_or_default();
        for to in outgoing {
            links.push((note.id, to));
        }
    }

    let (nodes, edges) = build_graph(&notes, &links);

    inertia::render("Graph/Index", props! { nodes => nodes, edges => edges })
}
