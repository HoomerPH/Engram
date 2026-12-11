use laravel::db::{self, col};
use laravel::http::client;
use laravel::model::create;
use serde_json::json;

use crate::models::Embedding;

pub struct Config {
    pub url: String,
    pub key: Option<String>,
    pub model: String,
}

pub fn config() -> Option<Config> {
    let url = std::env::var("EMBEDDING_API_URL").ok()?;
    let model = std::env::var("EMBEDDING_MODEL").unwrap_or_else(|_| "default".to_string());
    let key = std::env::var("EMBEDDING_API_KEY").ok().filter(|key| !key.is_empty());
    Some(Config { url, key, model })
}

pub async fn embed_texts(texts: &[String]) -> Option<Vec<Vec<f32>>> {
    let config = config()?;
    if texts.is_empty() {
        return Some(Vec::new());
    }

    let body = json!({ "model": config.model, "input": texts });
    let mut request = client::post(&config.url).accept_json().json(body);
    if let Some(key) = &config.key {
        request = request.header("authorization", format!("Bearer {key}"));
    }
    let response = request.await.ok()?;
    if !response.successful() {
        return None;
    }
    let body: serde_json::Value = response.json().ok()?;
    let data = body.get("data")?.as_array()?;

    let mut out = Vec::new();
    for item in data {
        let vector: Vec<f32> = item
            .get("embedding")?
            .as_array()?
            .iter()
            .filter_map(|value| value.as_f64())
            .map(|value| value as f32)
            .collect();
        out.push(vector);
    }
    if out.len() != texts.len() {
        return None;
    }
    Some(out)
}

pub fn to_blob(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|value| value.to_le_bytes()).collect()
}

pub fn from_blob(blob: &[u8]) -> Vec<f32> {
    blob.chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let (mut dot, mut na, mut nb) = (0.0f32, 0.0f32, 0.0f32);
    for i in 0..n {
        dot += a[i] * b[i];
        na += a[i] * a[i];
        nb += b[i] * b[i];
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

pub async fn store(owner_type: &str, owner_id: i64, model: &str, vector: &[f32]) -> laravel::Result<()> {
    db::table("embeddings")
        .filter(col("owner_type").eq(owner_type) & col("owner_id").eq(owner_id) & col("model").eq(model))
        .delete()
        .await?;

    create!(Embedding {
        owner_type: owner_type.to_string(),
        owner_id,
        model: model.to_string(),
        dim: vector.len() as i64,
        vector: to_blob(vector)
    })
    .await?;

    Ok(())
}

pub async fn remember_many(entries: &[(i64, String)]) {
    let Some(config) = config() else {
        return;
    };
    if entries.is_empty() {
        return;
    }
    let texts: Vec<String> = entries.iter().map(|entry| entry.1.clone()).collect();
    let Some(vectors) = embed_texts(&texts).await else {
        return;
    };
    for (entry, vector) in entries.iter().zip(vectors.iter()) {
        let _ = store("observation", entry.0, &config.model, vector).await;
    }
}
