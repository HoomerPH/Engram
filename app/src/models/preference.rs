use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Preference {
    pub id: i64,
    pub rule: String,
    #[default]
    pub scope: String,
    #[default]
    pub category: String,
    #[default]
    pub confidence: f64,
    pub status: String,
    pub reviewed_at: Option<Timestamp>,
    pub evidence: Option<String>,
    #[default]
    pub pinned: bool,
    pub superseded_by: Option<i64>,
    pub last_reinforced: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
}
