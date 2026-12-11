use std::path::Path;

use laravel::db::col;
use serde_json::json;

use crate::models::{Entity, Episode, Observation, Preference, Relation};

fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

pub async fn json(scope: Option<&str>) -> laravel::Result<serde_json::Value> {
    let entities = Entity::query().order_by("name").get().await?;
    let relations = Relation::query().get().await?;
    let names: std::collections::HashMap<i64, String> =
        entities.iter().map(|entity| (entity.id, entity.name.clone())).collect();

    let mut graph = Vec::new();
    for entity in &entities {
        let observations = Observation::query()
            .filter(Observation::entity_id.eq(entity.id))
            .get()
            .await?;
        let outgoing: Vec<serde_json::Value> = relations
            .iter()
            .filter(|relation| relation.from_id == entity.id)
            .map(|relation| {
                json!({
                    "to": names.get(&relation.to_id),
                    "type": relation.relation_type,
                    "weight": relation.weight,
                })
            })
            .collect();
        graph.push(json!({
            "entity": entity,
            "observations": observations,
            "relations": outgoing,
        }));
    }

    let mut preferences = Preference::query().get().await?;
    if let Some(scope) = scope {
        preferences.retain(|preference| preference.scope == scope || preference.scope == "global");
    }
    let episodes = Episode::query().get().await?;
    let exported_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    Ok(json!({
        "app": "engram",
        "version": env!("CARGO_PKG_VERSION"),
        "exported_at_unix": exported_at,
        "counts": { "entities": entities.len(), "relations": relations.len(), "preferences": preferences.len(), "episodes": episodes.len() },
        "entities": graph,
        "preferences": preferences,
        "episodes": episodes,
    }))
}

pub async fn markdown(root: &Path) -> laravel::Result<Vec<String>> {
    let dir = root.join("Exports");
    std::fs::create_dir_all(&dir)?;

    let entities = Entity::query().order_by("name").get().await?;
    let relations = Relation::query().get().await?;
    let names: std::collections::HashMap<i64, String> =
        entities.iter().map(|entity| (entity.id, entity.name.clone())).collect();

    let mut files = Vec::new();
    let mut index = String::from("# Engram memory export\n\nOne note per entity. Generated from the memory graph.\n\n");

    for entity in &entities {
        let observations = Observation::query()
            .filter(Observation::entity_id.eq(entity.id))
            .get()
            .await?;
        let outgoing: Vec<&Relation> = relations
            .iter()
            .filter(|relation| relation.from_id == entity.id)
            .collect();

        let mut note = format!(
            "---\ntype: {}\nexported: true\n---\n\n# {}\n\n",
            entity.entity_type, entity.name
        );
        if !observations.is_empty() {
            note.push_str("## Memories\n\n");
            for observation in &observations {
                note.push_str(&format!("- {}\n", observation.content));
            }
            note.push('\n');
        }
        if !outgoing.is_empty() {
            note.push_str("## Relations\n\n");
            for relation in &outgoing {
                let to = names.get(&relation.to_id).map(String::as_str).unwrap_or("?");
                note.push_str(&format!("- {} -> {}\n", relation.relation_type, to));
            }
        }

        let file = format!("{}.md", slug(&entity.name));
        std::fs::write(dir.join(&file), note)?;
        index.push_str(&format!(
            "- [[Exports/{}]] ({})\n",
            slug(&entity.name),
            entity.entity_type
        ));
        files.push(format!("Exports/{file}"));
    }

    let preferences = Preference::query().order_by(col("confidence").desc()).get().await?;
    if !preferences.is_empty() {
        let mut taste = String::from("# Taste\n\n");
        for preference in &preferences {
            taste.push_str(&format!(
                "- {} ({:.2}, {})\n",
                preference.rule, preference.confidence, preference.scope
            ));
        }
        std::fs::write(dir.join("taste.md"), taste)?;
        files.push("Exports/taste.md".to_string());
        index.push_str("- [[Exports/taste]]\n");
    }

    let episodes = Episode::query().get().await?;
    if !episodes.is_empty() {
        let mut log = String::from("# Episodes\n\n");
        for episode in &episodes {
            log.push_str(&format!("- {}\n", episode.summary));
        }
        std::fs::write(dir.join("episodes.md"), log)?;
        files.push("Exports/episodes.md".to_string());
        index.push_str("- [[Exports/episodes]]\n");
    }

    std::fs::write(dir.join("digest.md"), index)?;
    files.push("Exports/digest.md".to_string());

    Ok(files)
}
