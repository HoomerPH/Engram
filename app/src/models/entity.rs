use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Entity {
    pub id: i64,
    pub name: String,
    #[column("type")]
    #[default]
    pub entity_type: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
