use laravel::console::{Console, command};

use crate::embed;
use crate::models::{Embedding, Observation};

/// Embed observations that have no vector yet.
#[command("embed:backfill")]
async fn embed_backfill(console: &mut Console) {
    let Some(config) = embed::config() else {
        console.error("EMBEDDING_API_URL is not set");
        return;
    };

    let done: Vec<i64> = Embedding::query()
        .filter(Embedding::owner_type.eq("observation"))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.owner_id)
        .collect();

    let pending: Vec<Observation> = Observation::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|observation| !done.contains(&observation.id))
        .collect();

    let mut embedded = 0;
    for chunk in pending.chunks(32) {
        let texts: Vec<String> = chunk.iter().map(|observation| observation.content.clone()).collect();
        let Some(vectors) = embed::embed_texts(&texts).await else {
            console.error("embedding request failed");
            return;
        };
        for (observation, vector) in chunk.iter().zip(vectors.iter()) {
            if embed::store("observation", observation.id, &config.model, vector)
                .await
                .is_ok()
            {
                embedded += 1;
            }
        }
    }

    console.success(format!("Embedded {embedded} observations with {}", config.model));
}

/// Report whether the embedding endpoint is reachable.
#[command("embed:status")]
async fn embed_status(console: &mut Console) {
    let Some(config) = embed::config() else {
        console.warn("EMBEDDING_API_URL is not set; search falls back to keywords + graph.");
        return;
    };

    console.line(format!("endpoint: {}", config.url));
    console.line(format!("model:    {}", config.model));

    match embed::embed_texts(&["ping".to_string()]).await {
        Some(vectors) => {
            let dim = vectors.first().map(|vector| vector.len()).unwrap_or(0);
            console.success(format!("reachable ({dim} dimensions)"));
        }
        None => console.error("not responding; search falls back to keywords + graph."),
    }

    let stored = Embedding::query().count().await.unwrap_or(0);
    let observations = Observation::query().count().await.unwrap_or(0);
    console.line(format!("vectors:  {stored} stored / {observations} observations"));
}
