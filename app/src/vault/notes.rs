use std::path::{Path, PathBuf};

use crate::vault::indexer;

pub fn slug(text: &str) -> String {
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

pub async fn create(root: &Path, title: &str, content: &str, folder: &str, source: &str) -> laravel::Result<PathBuf> {
    let dir = root.join(folder);
    std::fs::create_dir_all(&dir)?;

    let base = slug(title);
    let base = if base.is_empty() {
        "untitled-note".to_string()
    } else {
        base
    };
    let mut path = dir.join(format!("{base}.md"));
    let mut suffix = 2;
    while path.exists() {
        path = dir.join(format!("{base}-{suffix}.md"));
        suffix += 1;
    }

    let note = format!("---\ntitle: {title}\nsource: {source}\n---\n\n{content}\n");
    std::fs::write(&path, note)?;
    let _ = indexer::index_vault(root).await;

    Ok(path)
}
