use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Embedding {
    pub id: i64,
    pub owner_type: String,
    pub owner_id: i64,
    pub model: String,
    pub dim: i64,
    pub vector: Vec<u8>,
    #[default]
    pub created_at: Timestamp,
}
