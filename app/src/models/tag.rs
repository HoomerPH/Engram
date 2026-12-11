use laravel::model::model;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
}
