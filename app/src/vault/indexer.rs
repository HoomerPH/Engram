use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use laravel::db::{self, col, values};
use laravel::model::{create, update};

use crate::models::{Note, Tag};

pub struct IndexResult {
    pub notes: usize,
    pub links: usize,
    pub tags: usize,
}

struct NoteEntry {
    id: i64,
    path: String,
    title: String,
    links: Vec<String>,
    tags: Vec<String>,
}

pub async fn index_vault(root: &Path) -> laravel::Result<IndexResult> {
    let mut files = Vec::new();
    collect_markdown(root, &mut files);

    let mut entries = Vec::new();

    for file in files {
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let path = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let (frontmatter, body) = split_frontmatter(&content);
        let prose = strip_code_fences(body);
        let title = frontmatter_value(frontmatter, "title")
            .or_else(|| first_heading(&prose))
            .unwrap_or_else(|| file_stem(&file));
        let hash = hash_content(&content);
        let source = frontmatter_value(frontmatter, "source").unwrap_or_else(|| "human".to_string());
        let mut tags = frontmatter_tags(frontmatter);
        tags.extend(body_tags(&prose));
        tags.sort();
        tags.dedup();
        let links = wiki_links(&prose);

        let mut note = match Note::query().filter(Note::path.eq(path.as_str())).first().await? {
            Some(note) => note,
            None => {
                create!(Note {
                    path: path.clone(),
                    title: title.clone(),
                    content_hash: Some(hash.clone()),
                    source: source.clone(),
                    reviewed_at: None,

                    deleted_at: None
                })
                .await?
            }
        };
        if note.title != title || note.content_hash.as_deref() != Some(hash.as_str()) || note.source != source {
            update!(note {
                title: title.clone(),
                content_hash: Some(hash),
                source: source
            })
            .await?;
        }

        entries.push(NoteEntry {
            id: note.id,
            path,
            title,
            links,
            tags,
        });
    }

    let mut by_path = HashMap::new();
    let mut by_title = HashMap::new();
    let mut by_stem = HashMap::new();
    for entry in &entries {
        let normalized = entry.path.trim_end_matches(".md").to_lowercase();
        by_path.insert(normalized.clone(), entry.id);
        by_title.insert(entry.title.to_lowercase(), entry.id);
        by_stem.insert(stem_of(&normalized), entry.id);
    }

    let mut link_count = 0;
    let mut tag_count = 0;

    for entry in &entries {
        db::table("note_links")
            .filter(col("from_note_id").eq(entry.id))
            .delete()
            .await?;

        let mut seen = HashSet::new();
        for link in &entry.links {
            let Some(target) = resolve_link(link, &by_path, &by_title, &by_stem) else {
                continue;
            };
            if target == entry.id || !seen.insert((target, link.clone())) {
                continue;
            }
            db::table("note_links")
                .insert(values! {
                    from_note_id: entry.id,
                    to_note_id: target,
                    link_text: link.clone(),
                })
                .await?;
            link_count += 1;
        }

        db::table("note_tags")
            .filter(col("note_id").eq(entry.id))
            .delete()
            .await?;

        for name in &entry.tags {
            let tag = match Tag::query().filter(Tag::name.eq(name.as_str())).first().await? {
                Some(tag) => tag,
                None => create!(Tag { name: name.clone() }).await?,
            };
            db::table("note_tags")
                .insert(values! { note_id: entry.id, tag_id: tag.id })
                .await?;
            tag_count += 1;
        }
    }

    Ok(IndexResult {
        notes: entries.len(),
        links: link_count,
        tags: tag_count,
    })
}

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            if !name.starts_with('.') {
                collect_markdown(&path, out);
            }
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

fn split_frontmatter(content: &str) -> (Option<&str>, &str) {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let Some(rest) = content.strip_prefix("---") else {
        return (None, content);
    };
    let Some(end) = rest.find("\n---") else {
        return (None, content);
    };
    let frontmatter = &rest[..end];
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']);
    (Some(frontmatter), body)
}

fn frontmatter_value(frontmatter: Option<&str>, key: &str) -> Option<String> {
    for line in frontmatter?.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let Some(value) = rest.strip_prefix(':') else {
            continue;
        };
        let value = value.trim().trim_matches(['"', '\'']);
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

fn frontmatter_tags(frontmatter: Option<&str>) -> Vec<String> {
    let Some(value) = frontmatter_value(frontmatter, "tags") else {
        return Vec::new();
    };
    value
        .trim_matches(['[', ']'])
        .split(',')
        .map(|tag| {
            tag.trim()
                .trim_matches(['"', '\''])
                .trim_start_matches('#')
                .to_lowercase()
        })
        .filter(|tag| !tag.is_empty())
        .collect()
}

fn first_heading(body: &str) -> Option<String> {
    body.lines().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("# ").map(|heading| heading.trim().to_string())
    })
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("untitled")
        .to_string()
}

fn stem_of(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_lowercase()
}

fn hash_content(content: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

fn strip_code_fences(body: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn body_tags(body: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#' {
            let previous = if i == 0 { ' ' } else { chars[i - 1] };
            if !previous.is_alphanumeric() {
                let mut j = i + 1;
                while j < chars.len() && (chars[j].is_alphanumeric() || matches!(chars[j], '-' | '_' | '/')) {
                    j += 1;
                }
                if j > i + 1 {
                    let tag: String = chars[i + 1..j].iter().collect();
                    if !tag.chars().all(|c| c.is_ascii_digit()) {
                        tags.push(tag.to_lowercase());
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    tags
}

fn wiki_links(body: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut rest = body;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            break;
        };
        let inner = &after[..end];
        let target = inner
            .split('|')
            .next()
            .unwrap_or(inner)
            .split('#')
            .next()
            .unwrap_or(inner)
            .trim();
        if !target.is_empty() {
            links.push(target.to_string());
        }
        rest = &after[end + 2..];
    }
    links
}

fn resolve_link(
    link: &str,
    by_path: &HashMap<String, i64>,
    by_title: &HashMap<String, i64>,
    by_stem: &HashMap<String, i64>,
) -> Option<i64> {
    let target = link.trim().replace('\\', "/").trim_end_matches(".md").to_lowercase();
    let target = target.trim_start_matches("./");

    by_path
        .get(target)
        .copied()
        .or_else(|| by_title.get(target).copied())
        .or_else(|| by_stem.get(&stem_of(target)).copied())
}
