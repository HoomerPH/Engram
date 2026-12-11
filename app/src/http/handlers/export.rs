use laravel::prelude::*;
use serde_json::json;

use crate::exporter;

pub async fn json() -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(exporter::json(None).await?))
}

pub async fn vault() -> laravel::Result<Json<serde_json::Value>> {
    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let files = exporter::markdown(std::path::Path::new(&root)).await?;
    Ok(Json(json!({ "ok": true, "files": files })))
}
