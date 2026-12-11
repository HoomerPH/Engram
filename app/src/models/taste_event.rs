use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TasteEvent {
    pub id: i64,
    pub kind: String,
    pub payload: String,
    #[default]
    pub created_at: Timestamp,
}
