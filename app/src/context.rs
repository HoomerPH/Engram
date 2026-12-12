use crate::embed;
use crate::models::{Embedding, Entity, Episode, Observation, Preference};

pub fn tokens(text: &str) -> usize {
    (text.chars().count() + 3) / 4
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    text.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
}

pub async fn search(query: &str, limit: usize) -> laravel::Result<Vec<Entity>> {
    let mut entities = Entity::query()
        .filter(Entity::name.contains(query))
        .limit(limit as u64)
        .get()
        .await?;

    let text_ids: Vec<i64> = Observation::query()
        .filter(Observation::content.contains(query))
        .limit((limit * 4) as u64)
        .get()
        .await?
        .into_iter()
        .map(|observation| observation.entity_id)
        .collect();
    if !text_ids.is_empty() {
        for entity in Entity::query()
            .filter(Entity::id.is_in(text_ids))
            .limit(limit as u64)
            .get()
            .await?
        {
            if !entities.iter().any(|existing| existing.id == entity.id) {
                entities.push(entity);
            }
        }
    }

    if embed::config().is_some() {
        if let Some(vector) = embed::embed_texts(&[query.to_string()])
            .await
            .and_then(|vectors| vectors.into_iter().next())
        {
            let rows: Vec<Embedding> = Embedding::query()
                .filter(Embedding::owner_type.eq("observation"))
                .get()
                .await?;
            let mut scored: Vec<(f32, i64)> = rows
                .iter()
                .filter_map(|row| {
                    let score = embed::cosine(&vector, &embed::from_blob(&row.vector));
                    (score >= 0.3).then_some((score, row.owner_id))
                })
                .collect();
            scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            let top: Vec<i64> = scored.iter().take(limit).map(|entry| entry.1).collect();
            if !top.is_empty() {
                let entity_ids: Vec<i64> = Observation::query()
                    .filter(Observation::id.is_in(top))
                    .get()
                    .await?
                    .into_iter()
                    .map(|observation| observation.entity_id)
                    .collect();
                if !entity_ids.is_empty() {
                    for entity in Entity::query().filter(Entity::id.is_in(entity_ids)).get().await? {
                        if !entities.iter().any(|existing| existing.id == entity.id) {
                            entities.push(entity);
                        }
                    }
                }
            }
        }
    }

    entities.truncate(limit);
    Ok(entities)
}

pub async fn pack(task: &str, scope: &str, budget: usize) -> laravel::Result<String> {
    let budget = budget.clamp(200, 8000);
    let taste_share = budget * 30 / 100;
    let episode_share = budget * 15 / 100;
    let memory_share = budget.saturating_sub(taste_share + episode_share);

    let mut out = String::new();

    let mut preferences: Vec<Preference> = Preference::query()
        .filter(Preference::superseded_by.is_null() & Preference::status.eq("approved"))
        .order_by(Preference::confidence.desc())
        .get()
        .await?
        .into_iter()
        .filter(|preference| preference.scope == "global" || preference.scope == scope)
        .collect();
    // Pinned rules lead regardless of confidence; confidence breaks ties.
    preferences.sort_by(|a, b| {
        b.pinned.cmp(&a.pinned).then_with(|| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    if !preferences.is_empty() {
        out.push_str("## TASTE\n");
        let mut used = 0;
        for preference in &preferences {
            let line = format!(
                "- {} ({:.2}, {}{})\n",
                preference.rule,
                preference.confidence,
                preference.scope,
                if preference.pinned { ", pinned" } else { "" }
            );
            if used + tokens(&line) > taste_share {
                break;
            }
            used += tokens(&line);
            out.push_str(&line);
        }
        out.push('\n');
    }

    if !task.trim().is_empty() {
        let entities = search(task, 6).await?;
        let mut used = 0;
        let mut body = String::new();
        for entity in &entities {
            let header = format!("### {} ({})\n", entity.name, entity.entity_type);
            let observations = Observation::query()
                .filter(Observation::entity_id.eq(entity.id))
                .get()
                .await?;
            let mut block = header;
            for observation in &observations {
                block.push_str(&format!("- {}\n", truncate(&observation.content, 220)));
            }
            block.push('\n');
            if used + tokens(&block) > memory_share {
                break;
            }
            used += tokens(&block);
            body.push_str(&block);
        }
        if !body.is_empty() {
            out.push_str("## RELEVANT MEMORY\n");
            out.push_str(&body);
        }
    }

    let episodes = Episode::query()
        .order_by(Episode::created_at.desc())
        .limit(3)
        .get()
        .await?;
    if !episodes.is_empty() {
        out.push_str("## RECENT EPISODES\n");
        let mut used = 0;
        for episode in &episodes {
            let line = format!("- {}\n", truncate(&episode.summary, 160));
            if used + tokens(&line) > episode_share {
                break;
            }
            used += tokens(&line);
            out.push_str(&line);
        }
    }

    Ok(out.trim_end().to_string())
}
