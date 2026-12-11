use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Relation {
    pub id: i64,
    pub from_id: i64,
    pub to_id: i64,
    #[column("type")]
    pub relation_type: String,
    #[default]
    pub weight: f64,
    #[default]
    pub created_at: Timestamp,
}
