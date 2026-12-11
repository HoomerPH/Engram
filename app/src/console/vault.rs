use laravel::console::{Console, command};

use crate::vault::indexer;

/// Index the markdown vault into the graph.
#[command("vault:index")]
async fn vault_index(console: &mut Console) {
    let root = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    match indexer::index_vault(std::path::Path::new(&root)).await {
        Ok(result) => console.success(format!(
            "Indexed {} notes, {} links, {} tags",
            result.notes, result.links, result.tags
        )),
        Err(error) => console.error(format!("Index failed: {error}")),
    }
}
