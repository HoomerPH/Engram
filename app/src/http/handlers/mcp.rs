use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::embed;
use crate::models::{Entity, Episode, Note, Observation, Preference, Relation, TasteEvent};
use crate::vault::indexer;

pub async fn handle(request: Request) -> laravel::Result<Json<Value>> {
    let message: Value = request.json()?;
    let id = message.get("id").cloned();
    let method = message.get("method").and_then(Value::as_str).unwrap_or_default();

    let result = match method {
        "initialize" => Some(json!({
            "protocolVersion": "2025-06-18",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "engram", "version": env!("CARGO_PKG_VERSION") }
        })),
        "ping" => Some(json!({})),
        "tools/list" => Some(json!({ "tools": tool_definitions() })),
        "tools/call" => Some(
            call_tool(message.get("params").cloned().unwrap_or_else(|| json!({})))
                .await
                .unwrap_or_else(|error| tool_result(format!("Error: {error}"), true)),
        ),
        _ => None,
    };

    Ok(Json(match (id, result) {
        (Some(id), Some(result)) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        (Some(id), None) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": "Method not found" }
        }),
        _ => Value::Null,
    }))
}

fn tool_result(text: impl Into<String>, is_error: bool) -> Value {
    json!({
        "content": [{ "type": "text", "text": text.into() }],
        "isError": is_error
    })
}

fn string_arg(args: &Value, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn string_list(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).map(String::from).collect())
        .unwrap_or_default()
}

async fn call_tool(params: Value) -> laravel::Result<Value> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

    match name {
        "memory_search" => memory_search(args).await,
        "context" => context_pack(args).await,
        "memory_export" => memory_export(args).await,
        "app_info" => app_info().await,
        "memory_read" => memory_read(args).await,
        "memory_write" => memory_write(args).await,
        "memory_forget" => memory_forget(args).await,
        "episode_save" => episode_save(args).await,
        "taste_record" => taste_record(args).await,
        "taste_list" => taste_list(args).await,
        "taste_propose" => taste_propose(args).await,
        "taste_approve" => taste_approve(args).await,
        "taste_reject" => taste_reject(args).await,
        "taste_delete" => taste_delete(args).await,
        "inbox_review" => inbox_review(args).await,
        "note_delete" => note_delete(args).await,
        "observation_delete" => observation_delete(args).await,
        "note_create" => note_create(args).await,
        "note_search" => note_search(args).await,
        "vault_index" => vault_index(args).await,
        other => Ok(tool_result(format!("Unknown tool: {other}"), true)),
    }
}

async fn app_info() -> laravel::Result<Value> {
    let home = std::env::current_dir().unwrap_or_default();
    let vault_path = crate::http::handlers::mcp_setup::resolve_vault_path(&home);
    let info = crate::http::handlers::mcp_setup::app_files_info(&home, &vault_path);
    Ok(tool_result(
        serde_json::to_string_pretty(&info).unwrap_or_default(),
        false,
    ))
}

async fn memory_write(args: Value) -> laravel::Result<Value> {
    let mut source_note_id = None;
    if let Some(term) = args.get("source_note").and_then(Value::as_str) {
        let found = Note::query().filter(Note::path.eq(term)).first().await?;
        let found = match found {
            Some(note) => Some(note),
            None => Note::query().filter(Note::title.eq(term)).first().await?,
        };
        source_note_id = found.map(|note| note.id);
    }

    let entries = args
        .get("entities")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut written = Vec::new();
    let mut pending: Vec<(i64, String)> = Vec::new();

    for entry in entries {
        let name = string_arg(&entry, "name");
        if name.is_empty() {
            continue;
        }
        let entity_type = entry
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("entity")
            .to_string();

        let entity = match Entity::query().filter(Entity::name.eq(name.as_str())).first().await? {
            Some(entity) => entity,
            None => {
                create!(Entity {
                    name: name.clone(),
                    entity_type
                })
                .await?
            }
        };

        if let Some(observations) = entry.get("observations").and_then(Value::as_array) {
            for content in observations.iter().filter_map(Value::as_str) {
                let observation = create!(Observation {
                    entity_id: entity.id,
                    content: content.to_string(),
                    source_note_id,
                    source_session_id: None
                })
                .await?;
                pending.push((observation.id, content.to_string()));
            }
        }

        if let Some(relations) = entry.get("relations").and_then(Value::as_array) {
            for relation in relations {
                let to_name = string_arg(relation, "to");
                let relation_type = string_arg(relation, "type");
                let Some(target) = Entity::query()
                    .filter(Entity::name.eq(to_name.as_str()))
                    .first()
                    .await?
                else {
                    continue;
                };
                let exists = Relation::query()
                    .filter(
                        Relation::from_id.eq(entity.id)
                            & Relation::to_id.eq(target.id)
                            & Relation::relation_type.eq(relation_type.as_str()),
                    )
                    .first()
                    .await?;
                if exists.is_none() {
                    create!(Relation {
                        from_id: entity.id,
                        to_id: target.id,
                        relation_type
                    })
                    .await?;
                }
            }
        }

        written.push(name);
    }

    embed::remember_many(&pending).await;

    Ok(tool_result(format!("Wrote {}", written.join(", ")), false))
}

async fn memory_search(args: Value) -> laravel::Result<Value> {
    let query = string_arg(&args, "query");
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(10) as usize;

    let mut results = Vec::new();
    for entity in crate::context::search(&query, limit).await? {
        let observations = Observation::query()
            .filter(Observation::entity_id.eq(entity.id))
            .get()
            .await?;
        results.push(json!({ "entity": entity, "observations": observations }));
    }

    Ok(tool_result(
        serde_json::to_string_pretty(&results).unwrap_or_default(),
        false,
    ))
}

async fn memory_read(args: Value) -> laravel::Result<Value> {
    let names = string_list(&args, "names");
    let mut results = Vec::new();

    for name in names {
        let Some(entity) = Entity::query().filter(Entity::name.eq(name.as_str())).first().await? else {
            continue;
        };
        let observations = Observation::query()
            .filter(Observation::entity_id.eq(entity.id))
            .get()
            .await?;
        let relations = Relation::query().filter(Relation::from_id.eq(entity.id)).get().await?;
        results.push(json!({ "entity": entity, "observations": observations, "relations": relations }));
    }

    Ok(tool_result(
        serde_json::to_string_pretty(&results).unwrap_or_default(),
        false,
    ))
}

async fn memory_forget(args: Value) -> laravel::Result<Value> {
    let names = string_list(&args, "names");
    if names.is_empty() {
        return Ok(tool_result(
            "memory_forget requires at least one entity name in names",
            true,
        ));
    }
    let mut removed: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    for name in &names {
        let Some(entity) = Entity::query().filter(Entity::name.eq(name.as_str())).first().await? else {
            missing.push(name.clone());
            continue;
        };
        let observations = Observation::query()
            .filter(Observation::entity_id.eq(entity.id))
            .get()
            .await?;
        for observation in &observations {
            crate::http::handlers::review::delete_embeddings("observation", observation.id).await?;
        }
        crate::http::handlers::review::delete_embeddings("entity", entity.id).await?;
        let count = observations.len();
        entity.delete().await?;
        removed.push(format!("{name} ({count} observations)"));
    }

    let mut parts: Vec<String> = Vec::new();
    if !removed.is_empty() {
        parts.push(format!("Forgot {}", removed.join(", ")));
    }
    if !missing.is_empty() {
        parts.push(format!("Not found: {}", missing.join(", ")));
    }
    Ok(tool_result(parts.join("; "), removed.is_empty()))
}

async fn episode_save(args: Value) -> laravel::Result<Value> {
    let summary = string_arg(&args, "summary");
    let session_id = args.get("session_id").and_then(Value::as_str).map(String::from);

    let episode = create!(Episode {
        summary,
        session_id,
        started_at: None,
        ended_at: None
    })
    .await?;

    Ok(tool_result(format!("Saved episode {}", episode.id), false))
}

fn id_arg(args: &Value) -> Option<i64> {
    args.get("id")
        .and_then(Value::as_i64)
        .or_else(|| args.get("id").and_then(Value::as_u64).map(|v| v as i64))
}

fn excerpt(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max_chars).collect::<String>())
    }
}

async fn taste_approve(args: Value) -> laravel::Result<Value> {
    let Some(id) = id_arg(&args) else {
        return Ok(tool_result("id is required", true));
    };
    match crate::taste::approve(id).await? {
        Some((from, rule)) => Ok(tool_result(
            format!("Approved taste preference {id} (was {from}): {rule}"),
            false,
        )),
        None => Ok(tool_result(format!("Preference {id} not found"), true)),
    }
}

async fn taste_reject(args: Value) -> laravel::Result<Value> {
    let Some(id) = id_arg(&args) else {
        return Ok(tool_result("id is required", true));
    };
    match crate::taste::reject(id).await? {
        Some((from, rule)) => Ok(tool_result(
            format!("Rejected taste preference {id} (was {from}): {rule}"),
            false,
        )),
        None => Ok(tool_result(format!("Preference {id} not found"), true)),
    }
}

async fn taste_delete(args: Value) -> laravel::Result<Value> {
    let Some(id) = id_arg(&args) else {
        return Ok(tool_result("id is required", true));
    };
    match crate::taste::delete(id).await? {
        Some(rule) => Ok(tool_result(format!("Deleted taste preference {id}: {rule}"), false)),
        None => Ok(tool_result(format!("Preference {id} not found"), true)),
    }
}

async fn inbox_review(args: Value) -> laravel::Result<Value> {
    let Some(id) = id_arg(&args) else {
        return Ok(tool_result("id is required", true));
    };
    let action = string_arg(&args, "action");
    match action.as_str() {
        "approve" => match crate::http::handlers::review::approve_note(id).await? {
            Some(note) => Ok(tool_result(format!("Approved note {id} ({})", note.title), false)),
            None => Ok(tool_result(format!("Note {id} not found"), true)),
        },
        "reject" => match crate::http::handlers::review::trash_note(id).await? {
            crate::http::handlers::review::TrashOutcome::Trashed(note) => Ok(tool_result(
                format!("Rejected note {id} ({}); moved to Trash", note.title),
                false,
            )),
            crate::http::handlers::review::TrashOutcome::AlreadyTrashed(note) => Ok(tool_result(
                format!("Note {id} ({}) is already in Trash", note.title),
                false,
            )),
            crate::http::handlers::review::TrashOutcome::NotFound => {
                Ok(tool_result(format!("Note {id} not found"), true))
            }
        },
        _ => Ok(tool_result("action must be approve or reject", true)),
    }
}

async fn note_delete(args: Value) -> laravel::Result<Value> {
    let Some(id) = id_arg(&args) else {
        return Ok(tool_result("id is required", true));
    };
    match crate::http::handlers::review::trash_note(id).await? {
        crate::http::handlers::review::TrashOutcome::Trashed(note) => {
            Ok(tool_result(format!("Moved note {id} ({}) to Trash", note.title), false))
        }
        crate::http::handlers::review::TrashOutcome::AlreadyTrashed(note) => Ok(tool_result(
            format!("Note {id} ({}) is already in Trash", note.title),
            false,
        )),
        crate::http::handlers::review::TrashOutcome::NotFound => Ok(tool_result(format!("Note {id} not found"), true)),
    }
}

async fn observation_delete(args: Value) -> laravel::Result<Value> {
    let Some(id) = id_arg(&args) else {
        return Ok(tool_result("id is required", true));
    };
    match crate::http::handlers::review::delete_observation(id).await? {
        Some(deleted) => Ok(tool_result(
            format!(
                "Deleted memory observation {id} from {}: {}",
                deleted.entity_name,
                excerpt(&deleted.content, 120)
            ),
            false,
        )),
        None => Ok(tool_result(format!("Observation {id} not found"), true)),
    }
}

async fn taste_record(args: Value) -> laravel::Result<Value> {
    let kind = string_arg(&args, "kind");
    let payload = args.get("payload").map(Value::to_string).unwrap_or_default();

    let event = create!(TasteEvent { kind, payload }).await?;

    Ok(tool_result(format!("Recorded taste event {}", event.id), false))
}

async fn taste_list(args: Value) -> laravel::Result<Value> {
    let scope = args.get("scope").and_then(Value::as_str).map(String::from);
    let status_filter = args.get("status").and_then(Value::as_str).unwrap_or("");

    let mut query = Preference::query().filter(Preference::superseded_by.is_null());
    match status_filter {
        "pending" | "approved" | "rejected" => {
            query = query.filter(Preference::status.eq(status_filter));
        }
        "all" => {}
        _ => {
            query = query.filter(Preference::status.eq("approved") | Preference::status.eq("pending"));
        }
    }
    if let Some(scope) = scope {
        query = query.filter(Preference::scope.eq(scope));
    }
    let mut preferences = query.order_by(Preference::confidence.desc()).get().await?;
    preferences.sort_by(|a, b| {
        b.pinned.cmp(&a.pinned).then_with(|| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    Ok(tool_result(
        serde_json::to_string_pretty(&preferences).unwrap_or_default(),
        false,
    ))
}

async fn note_create(args: Value) -> laravel::Result<Value> {
    let title = string_arg(&args, "title");
    if title.is_empty() {
        return Ok(tool_result("title is required", true));
    }
    let content = string_arg(&args, "content");
    let folder = args.get("folder").and_then(Value::as_str).unwrap_or("Inbox");
    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());

    match crate::vault::notes::create(std::path::Path::new(&root), &title, &content, folder, "agent").await {
        Ok(path) => Ok(tool_result(format!("Created {}", path.display()), false)),
        Err(error) => Ok(tool_result(format!("Could not create note: {error}"), true)),
    }
}

async fn note_search(args: Value) -> laravel::Result<Value> {
    let query = string_arg(&args, "query");
    let notes = Note::query()
        .filter(Note::title.contains(query.as_str()))
        .limit(20)
        .get()
        .await?;

    Ok(tool_result(
        serde_json::to_string_pretty(&notes).unwrap_or_default(),
        false,
    ))
}

async fn vault_index(_args: Value) -> laravel::Result<Value> {
    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    match indexer::index_vault(std::path::Path::new(&root)).await {
        Ok(result) => Ok(tool_result(
            format!(
                "Indexed {} notes, {} links, {} tags",
                result.notes, result.links, result.tags
            ),
            false,
        )),
        Err(error) => Ok(tool_result(format!("Index failed: {error}"), true)),
    }
}

async fn taste_propose(args: Value) -> laravel::Result<Value> {
    let rule = string_arg(&args, "rule");
    if rule.is_empty() {
        return Ok(tool_result("rule is required", true));
    }
    let scope = args
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("global")
        .to_string();
    let category = args
        .get("category")
        .and_then(Value::as_str)
        .unwrap_or("general")
        .to_string();
    let evidence = args.get("evidence").and_then(Value::as_str);

    match crate::taste::propose(&rule, &scope, &category, evidence).await? {
        crate::taste::Outcome::Reinforced { id, confidence } => Ok(tool_result(
            format!("Reinforced preference {id} (confidence {confidence:.2})"),
            false,
        )),
        crate::taste::Outcome::Created { id } => Ok(tool_result(
            format!("Created preference {id} (pending approval)"),
            false,
        )),
        crate::taste::Outcome::Conflict { existing, created } => Ok(tool_result(
            format!(
                "Conflict: preference {created} conflicts with {existing}; new rule pending approval, both kept for review"
            ),
            false,
        )),
    }
}

async fn context_pack(args: Value) -> laravel::Result<Value> {
    let task = string_arg(&args, "task");
    let scope = args
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("global")
        .to_string();
    let budget = args.get("budget").and_then(Value::as_u64).unwrap_or(1200) as usize;

    match crate::context::pack(&task, &scope, budget).await {
        Ok(text) => Ok(tool_result(text, false)),
        Err(error) => Ok(tool_result(format!("Error: {error}"), true)),
    }
}

async fn memory_export(args: Value) -> laravel::Result<Value> {
    let format = args.get("format").and_then(Value::as_str).unwrap_or("json");
    let scope = args.get("scope").and_then(Value::as_str);

    if format == "markdown" {
        let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
        let files = crate::exporter::markdown(std::path::Path::new(&root)).await?;
        return Ok(tool_result(format!("Wrote {}", files.join(", ")), false));
    }

    let value = crate::exporter::json(scope).await?;
    Ok(tool_result(
        serde_json::to_string_pretty(&value).unwrap_or_default(),
        false,
    ))
}

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "memory_search",
            "description": "Search the memory graph for entities by name.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "integer" }
                },
                "required": ["query"]
            }
        },
        {
            "name": "memory_read",
            "description": "Read entities with their observations and relations.",
            "inputSchema": {
                "type": "object",
                "properties": { "names": { "type": "array", "items": { "type": "string" } } },
                "required": ["names"]
            }
        },
        {
            "name": "memory_write",
            "description": "Create or update entities, add observations, and link relations.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "entities": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string" },
                                "type": { "type": "string" },
                                "observations": { "type": "array", "items": { "type": "string" } },
                                "relations": {
                                    "type": "array",
                                    "items": {
                                        "type": "object",
                                        "properties": { "to": { "type": "string" }, "type": { "type": "string" } }
                                    }
                                }
                            },
                            "required": ["name"]
                        }
                    },
                    "source_note": { "type": "string" }
                },
                "required": ["entities"]
            }
        },
        {
            "name": "memory_forget",
            "description": "Delete entities and everything linked to them.",
            "inputSchema": {
                "type": "object",
                "properties": { "names": { "type": "array", "items": { "type": "string" } } },
                "required": ["names"]
            }
        },
        {
            "name": "episode_save",
            "description": "Save a session summary as an episode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "summary": { "type": "string" },
                    "session_id": { "type": "string" }
                },
                "required": ["summary"]
            }
        },
        {
            "name": "taste_record",
            "description": "Record a taste signal (correction, edit, rejection, praise).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string" },
                    "payload": {}
                },
                "required": ["kind"]
            }
        },
        {
            "name": "taste_list",
            "description": "List learned preferences, highest confidence first.",
            "inputSchema": {
                "type": "object",
                "properties": { "scope": { "type": "string" } }
            }
        },
        {
            "name": "note_create",
            "description": "Create a markdown note in the vault and index it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "content": { "type": "string" },
                    "folder": { "type": "string" }
                },
                "required": ["title", "content"]
            }
        },
        {
            "name": "note_search",
            "description": "Search indexed notes by title.",
            "inputSchema": {
                "type": "object",
                "properties": { "query": { "type": "string" } },
                "required": ["query"]
            }
        },
        {
            "name": "vault_index",
            "description": "Reindex the markdown vault into the graph.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "taste_propose",
            "description": "Propose a preference. Engram dedupes, reinforces or flags conflicts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "rule": { "type": "string" },
                    "scope": { "type": "string" },
                    "category": { "type": "string" },
                    "evidence": { "type": "string" }
                },
                "required": ["rule"]
            }
        },
        {
            "name": "context",
            "description": "Session-start context: taste rules, relevant memories and recent episodes, packed into a token budget.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string" },
                    "scope": { "type": "string" },
                    "budget": { "type": "integer" }
                }
            }
        },
        {
            "name": "memory_export",
            "description": "Export the memory graph: json (full graph with provenance) or markdown (notes written into the vault).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "format": { "type": "string", "enum": ["json", "markdown"] },
                    "scope": { "type": "string" }
                }
            }
        },
        {
            "name": "app_info",
            "description": "Report local app paths (server home, .env, database, logs, vault) and layout for inspection/customization. Paths only, never secrets.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "taste_approve",
            "description": "Approve a pending taste rule (or reinstate a rejected one) so it is included in context(). Only when the user instructs it.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"]
            }
        },
        {
            "name": "taste_reject",
            "description": "Reject a taste rule: excluded from context() but retained and reinstatable. Distinct from taste_delete (permanent).",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"]
            }
        },
        {
            "name": "taste_delete",
            "description": "Permanently delete a taste rule by id. Irreversible; prefer taste_reject when unsure.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"]
            }
        },
        {
            "name": "inbox_review",
            "description": "Approve or reject an agent-written NOTE in the Note Inbox by id (reject moves it to Trash). For taste rules use taste_approve/taste_reject instead.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "integer" },
                    "action": { "type": "string", "enum": ["approve", "reject"] }
                },
                "required": ["id", "action"]
            }
        },
        {
            "name": "note_delete",
            "description": "Move a note to Trash by id (soft delete, restorable from Trash). Does not permanently erase the file.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"]
            }
        },
        {
            "name": "observation_delete",
            "description": "Delete a single memory observation by id (and its embeddings); removes the entity too if it was the last observation.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"]
            }
        }
    ])
}
