use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Episode {
    pub id: i64,
    pub session_id: Option<String>,
    pub summary: String,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
}
