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
            let created = create_preference(rule, scope, category, 0.3, evidence).await?;
            return Ok(Outcome::Conflict {
                existing: existing.id,
                created: created.id,
            });
        }
    }

    let created = create_preference(rule, scope, category, 0.5, evidence).await?;
    Ok(Outcome::Created { id: created.id })
}

async fn create_preference(
    rule: &str,
    scope: &str,
    category: &str,
    confidence: f64,
    evidence: Option<&str>,
) -> laravel::Result<Preference> {
    create!(Preference {
        rule: rule.to_string(),
        scope: scope.to_string(),
        category: category.to_string(),
        confidence,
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
