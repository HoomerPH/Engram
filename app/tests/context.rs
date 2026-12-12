use app::context;
use app::models::{Entity, Observation, Preference};
use laravel::testing::prelude::*;

async fn make_preference(
    rule: &str,
    scope: &str,
    confidence: f64,
    pinned: bool,
    superseded_by: Option<i64>,
) -> app::models::Preference {
    laravel::model::create!(Preference {
        rule: rule.to_string(),
        scope: scope.to_string(),
        category: "test".to_string(),
        confidence,
        status: "approved".to_string(),
        reviewed_at: None,
        evidence: None,
        pinned,
        superseded_by,
        last_reinforced: None
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn pack_includes_global_and_requested_scope_but_excludes_other_projects(app: Application) {
    let _ = app;
    make_preference("Global rule about walnut joinery.", "global", 0.7, false, None).await;
    make_preference("Project rule about zebra sketches.", "project:engram", 0.6, false, None).await;
    make_preference(
        "Foreign rule about quantum yak grooming.",
        "project:other",
        0.95,
        false,
        None,
    )
    .await;

    let packed = context::pack("anything", "project:engram", 1000).await.unwrap();

    assert!(packed.contains("walnut joinery"), "global rule missing:\n{packed}");
    assert!(packed.contains("zebra sketches"), "project rule missing:\n{packed}");
    assert!(
        !packed.contains("quantum yak grooming"),
        "foreign project rule leaked:\n{packed}"
    );
}

#[laravel::test]
async fn pack_lists_pinned_rules_before_unpinned(app: Application) {
    let _ = app;
    make_preference(
        "Unpinned high confidence rule about marble.",
        "global",
        0.9,
        false,
        None,
    )
    .await;
    make_preference("Pinned low confidence rule about granite.", "global", 0.4, true, None).await;

    let packed = context::pack("anything", "global", 1000).await.unwrap();

    let pinned_at = packed.find("granite").expect("pinned rule missing");
    let unpinned_at = packed.find("marble").expect("unpinned rule missing");
    assert!(pinned_at < unpinned_at, "pinned rule must come first:\n{packed}");
}

#[laravel::test]
async fn pack_excludes_superseded_rules(app: Application) {
    let _ = app;
    let winner = make_preference("Current rule about cedar shelving.", "global", 0.8, false, None).await;
    make_preference(
        "Superseded rule about asbestos roofing.",
        "global",
        0.99,
        false,
        Some(winner.id),
    )
    .await;

    let packed = context::pack("anything", "global", 1000).await.unwrap();

    assert!(packed.contains("cedar shelving"), "current rule missing:\n{packed}");
    assert!(
        !packed.contains("asbestos roofing"),
        "superseded rule leaked:\n{packed}"
    );
}

#[laravel::test]
async fn pack_excludes_pending_and_rejected_rules(app: Application) {
    let _ = app;
    make_preference("Approved rule about birch panels.", "global", 0.7, false, None).await;
    for (rule, status) in [
        ("Pending rule about poplar doors.", "pending"),
        ("Rejected rule about asbestos tiles.", "rejected"),
    ] {
        laravel::model::create!(Preference {
            rule: rule.to_string(),
            scope: "global".to_string(),
            category: "test".to_string(),
            confidence: 0.99,
            status: status.to_string(),
            reviewed_at: None,
            evidence: None,
            pinned: false,
            superseded_by: None,
            last_reinforced: None
        })
        .await
        .unwrap();
    }

    let packed = context::pack("anything", "global", 1000).await.unwrap();

    assert!(packed.contains("birch panels"), "approved rule missing:\n{packed}");
    assert!(!packed.contains("poplar doors"), "pending rule leaked:\n{packed}");
    assert!(!packed.contains("asbestos tiles"), "rejected rule leaked:\n{packed}");
}

#[laravel::test]
async fn search_finds_entities_by_observation_text(app: Application) {
    let _ = app;
    let entity = laravel::model::create!(Entity {
        name: "engram-search-test".to_string(),
        entity_type: "project".to_string()
    })
    .await
    .unwrap();
    laravel::model::create!(Observation {
        entity_id: entity.id,
        content: "The vault indexer parses wikilinks.".to_string(),
        source_note_id: None,
        source_session_id: None
    })
    .await
    .unwrap();

    let hits = context::search("wikilinks", 5).await.unwrap();
    assert!(hits.iter().any(|hit| hit.id == entity.id));
}

#[laravel::test]
async fn pack_includes_taste_and_stays_within_budget(app: Application) {
    let _ = app;
    let preference = Preference::query().first().await.unwrap();
    if preference.is_none() {
        laravel::model::create!(Preference {
            rule: "Prefer project-scoped configuration over global.".to_string(),
            scope: "global".to_string(),
            category: "tooling".to_string(),
            confidence: 0.8,
            status: "approved".to_string(),
            reviewed_at: None,
            evidence: None,
            pinned: false,
            superseded_by: None,
            last_reinforced: None
        })
        .await
        .unwrap();
    }

    let packed = context::pack("install skills", "global", 400).await.unwrap();
    assert!(packed.contains("## TASTE"));
    assert!(context::tokens(&packed) <= 400);
}
