use app::embed::{cosine, from_blob, store, to_blob};
use app::models::Embedding;
use laravel::testing::prelude::*;

#[laravel::test]
async fn vectors_round_trip_and_score() {
    let vector = vec![0.1f32, -0.4, 0.9];
    let blob = to_blob(&vector);
    assert_eq!(from_blob(&blob), vector);
    assert!((cosine(&vector, &vector) - 1.0).abs() < 1e-5);
    assert!(cosine(&vector, &[1.0, 0.0, 0.0]) < 0.5);
}

#[laravel::test]
async fn storing_an_embedding_replaces_the_old_one(app: Application) {
    let _ = app;
    store("observation", 1, "test-model", &[0.1, 0.2]).await.unwrap();
    store("observation", 1, "test-model", &[0.3, 0.4]).await.unwrap();
    let rows = Embedding::query()
        .filter(Embedding::owner_id.eq(1))
        .get()
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(from_blob(&rows[0].vector), vec![0.3, 0.4]);
}
