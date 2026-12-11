use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Observation {
    pub id: i64,
    pub entity_id: i64,
    pub content: String,
    pub source_note_id: Option<i64>,
    pub source_session_id: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
