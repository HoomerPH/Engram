use std::collections::HashSet;

use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::models::Preference;

#[derive(Debug)]
pub enum Outcome {
    Reinforced { id: i64, confidence: f64 },
    Created { id: i64 },
    Conflict { existing: i64, created: i64 },
}

pub async fn propose(rule: &str, scope: &str, category: &str, evidence: Option<&str>) -> laravel::Result<Outcome> {
    propose_inner(rule, scope, category, evidence, "pending").await
}

/// Like propose, but the resulting rule is immediately approved.
/// Used by demo seeding so the demo starts with one active rule.
pub async fn propose_approved(
    rule: &str,
    scope: &str,
    category: &str,
    evidence: Option<&str>,
) -> laravel::Result<Outcome> {
    propose_inner(rule, scope, category, evidence, "approved").await
}

async fn propose_inner(
    rule: &str,
    scope: &str,
    category: &str,
    evidence: Option<&str>,
    initial_status: &str,
) -> laravel::Result<Outcome> {
    let normalized = normalize(rule);
    let candidates = Preference::query()
        .filter(Preference::scope.eq(scope) & Preference::superseded_by.is_null())
        .get()
        .await?;

    let mut best: Option<(f64, Preference)> = None;
    for candidate in candidates {
        let score = overlap(&normalized, &normalize(&candidate.rule));
        if best.as_ref().map(|(best_score, _)| score > *best_score).unwrap_or(true) {
            best = Some((score, candidate));
        }
    }

    if let Some((score, existing)) = best {
        if score >= 0.8 {
            let confidence = (existing.confidence + 0.1).min(1.0);
            let merged = merge_evidence(existing.evidence.as_deref(), evidence);
            let last_reinforced: Option<Timestamp> = Some(laravel::now().into());
            let mut preference = existing;
            update!(preference {
                confidence,
                evidence: merged,
                last_reinforced
            })
            .await?;
            return Ok(Outcome::Reinforced {
                id: preference.id,
                confidence,
            });
        }

        if score >= 0.5 && contradicts(&normalized, &normalize(&existing.rule)) {
            let created = create_preference(rule, scope, category, 0.3, evidence, initial_status).await?;
            return Ok(Outcome::Conflict {
                existing: existing.id,
                created: created.id,
            });
        }
    }

    let created = create_preference(rule, scope, category, 0.5, evidence, initial_status).await?;
    Ok(Outcome::Created { id: created.id })
}

/// Approve a taste rule (any current status). Returns
/// (previous_status, rule) or None when the id does not exist.
pub async fn approve(id: i64) -> laravel::Result<Option<(String, String)>> {
    set_status(id, "approved").await
}

/// Reject a taste rule (any current status; excluded from context).
/// Returns (previous_status, rule) or None when the id does not exist.
pub async fn reject(id: i64) -> laravel::Result<Option<(String, String)>> {
    set_status(id, "rejected").await
}

async fn set_status(id: i64, status: &str) -> laravel::Result<Option<(String, String)>> {
    let Some(mut preference) = Preference::find(id).await? else {
        return Ok(None);
    };
    let previous = preference.status.clone();
    let rule = preference.rule.clone();
    let reviewed_at: Option<Timestamp> = Some(laravel::now().into());
    update!(preference {
        status: status.to_string(),
        reviewed_at
    })
    .await?;
    Ok(Some((previous, rule)))
}

/// Permanently delete a taste rule. Returns its text, or None when
/// the id does not exist. Distinct from reject (soft, reversible).
pub async fn delete(id: i64) -> laravel::Result<Option<String>> {
    let Some(preference) = Preference::find(id).await? else {
        return Ok(None);
    };
    let rule = preference.rule.clone();
    preference.delete().await?;
    Ok(Some(rule))
}

async fn create_preference(
    rule: &str,
    scope: &str,
    category: &str,
    confidence: f64,
    evidence: Option<&str>,
    status: &str,
) -> laravel::Result<Preference> {
    create!(Preference {
        rule: rule.to_string(),
        scope: scope.to_string(),
        category: category.to_string(),
        confidence,
        status: status.to_string(),
        reviewed_at: None,
        evidence: evidence.map(String::from),
        pinned: false,
        superseded_by: None,
        last_reinforced: None
    })
    .await
}

fn normalize(rule: &str) -> String {
    rule.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_string()
}

fn tokens(text: &str) -> HashSet<String> {
    const STOPWORDS: [&str; 14] = [
        "the", "a", "an", "to", "of", "in", "on", "for", "and", "or", "is", "it", "this", "that",
    ];
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|token| token.len() > 1 && !STOPWORDS.contains(token))
        .map(String::from)
        .collect()
}

fn overlap(a: &str, b: &str) -> f64 {
    let (ta, tb) = (tokens(a), tokens(b));
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let shared = ta.intersection(&tb).count() as f64;
    let smallest = ta.len().min(tb.len()) as f64;
    shared / smallest
}

fn contradicts(a: &str, b: &str) -> bool {
    const NEGATIONS: [&str; 6] = ["never", "avoid", "don't", "do not", "without", "stop"];
    let negated = |text: &str| NEGATIONS.iter().any(|word| text.contains(word));
    negated(a) != negated(b)
}

fn merge_evidence(existing: Option<&str>, incoming: Option<&str>) -> Option<String> {
    match (existing, incoming) {
        (Some(existing), Some(incoming)) if !existing.is_empty() => Some(format!("{existing}, {incoming}")),
        (Some(existing), _) if !existing.is_empty() => Some(existing.to_string()),
        (_, Some(incoming)) => Some(incoming.to_string()),
        _ => None,
    }
}
