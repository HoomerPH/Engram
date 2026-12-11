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
