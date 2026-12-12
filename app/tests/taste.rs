use laravel::testing::prelude::*;

#[laravel::test]
async fn proposing_a_new_rule_creates_it(app: Application) {
    let _ = app;

    let outcome = app::taste::propose(
        "Prefer named exports over default exports.",
        "global",
        "style",
        Some("test"),
    )
    .await
    .unwrap();

    assert!(matches!(outcome, app::taste::Outcome::Created { .. }));
}

#[laravel::test]
async fn proposing_a_similar_rule_reinforces_it(app: Application) {
    let _ = app;

    app::taste::propose("Prefer named exports over default exports.", "global", "style", None)
        .await
        .unwrap();
    let second = app::taste::propose(
        "Prefer named exports over default-export syntax.",
        "global",
        "style",
        None,
    )
    .await
    .unwrap();

    match second {
        app::taste::Outcome::Reinforced { confidence, .. } => assert!(confidence > 0.5),
        other => panic!("expected reinforced, got {other:?}"),
    }
}

#[laravel::test]
async fn same_rule_in_a_different_scope_is_not_reinforced(app: Application) {
    let _ = app;

    app::taste::propose("Prefer tabs for indentation.", "global", "style", None)
        .await
        .unwrap();
    let scoped = app::taste::propose("Prefer tabs for indentation.", "project:engram", "style", None)
        .await
        .unwrap();

    // Scope isolation: the project rule is its own preference, not a
    // reinforcement of the global one.
    assert!(matches!(scoped, app::taste::Outcome::Created { .. }));
    assert_eq!(app::models::Preference::query().count().await.unwrap(), 2);
}

#[laravel::test]
async fn a_contradicting_rule_is_flagged_not_merged(app: Application) {
    let _ = app;

    app::taste::propose("Always use default exports.", "global", "style", None)
        .await
        .unwrap();
    let second = app::taste::propose("Never use default exports.", "global", "style", None)
        .await
        .unwrap();

    assert!(matches!(second, app::taste::Outcome::Conflict { .. }));
}

#[laravel::test]
async fn proposed_rules_start_pending_until_approved(app: Application) {
    let _ = app;
    let outcome = app::taste::propose("Prefer walnut hedges along driveways.", "global", "style", None)
        .await
        .unwrap();
    let id = match outcome {
        app::taste::Outcome::Created { id } => id,
        other => panic!("expected Created, got {other:?}"),
    };

    let stored = app::models::Preference::find(id).await.unwrap().unwrap();
    assert_eq!(stored.status, "pending");

    let packed_before = app::context::pack("gardening", "global", 1000).await.unwrap();
    assert!(
        !packed_before.contains("walnut hedges"),
        "pending rule leaked:\n{packed_before}"
    );

    let (from, _rule) = app::taste::approve(id).await.unwrap().unwrap();
    assert_eq!(from, "pending");
    let stored = app::models::Preference::find(id).await.unwrap().unwrap();
    assert_eq!(stored.status, "approved");
    assert!(stored.reviewed_at.is_some());

    let packed_after = app::context::pack("gardening", "global", 1000).await.unwrap();
    assert!(
        packed_after.contains("walnut hedges"),
        "approved rule missing:\n{packed_after}"
    );
}

#[laravel::test]
async fn reject_then_reinstate_then_delete(app: Application) {
    let _ = app;
    let outcome = app::taste::propose_approved("Prefer cedar fences over vinyl.", "global", "style", None)
        .await
        .unwrap();
    let id = match outcome {
        app::taste::Outcome::Created { id } => id,
        other => panic!("expected Created, got {other:?}"),
    };
    assert_eq!(
        app::models::Preference::find(id).await.unwrap().unwrap().status,
        "approved"
    );

    let (from, _) = app::taste::reject(id).await.unwrap().unwrap();
    assert_eq!(from, "approved");
    let packed = app::context::pack("gardening", "global", 1000).await.unwrap();
    assert!(!packed.contains("cedar fences"), "rejected rule leaked:\n{packed}");

    let (from, _) = app::taste::approve(id).await.unwrap().unwrap();
    assert_eq!(from, "rejected");

    let rule = app::taste::delete(id).await.unwrap().unwrap();
    assert!(rule.contains("cedar fences"));
    assert!(app::models::Preference::find(id).await.unwrap().is_none());
    assert!(app::taste::approve(id).await.unwrap().is_none());
}

#[laravel::test]
async fn reinforcing_a_pending_rule_keeps_it_pending(app: Application) {
    let _ = app;
    app::taste::propose("Prefer slate roofs for cottages.", "global", "style", None)
        .await
        .unwrap();
    app::taste::propose("Prefer slate roofs on cottages.", "global", "style", None)
        .await
        .unwrap();

    let stored = app::models::Preference::query().first().await.unwrap().unwrap();
    assert_eq!(stored.status, "pending");
}
