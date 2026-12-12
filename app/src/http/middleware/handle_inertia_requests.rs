use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Note, Preference};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let notes_count = Note::query()
            .filter(Note::deleted_at.is_null())
            .count()
            .await
            .unwrap_or(0);
        let inbox_count = Note::query()
            .filter(Note::deleted_at.is_null())
            .filter(Note::path.starts_with("Inbox/"))
            .count()
            .await
            .unwrap_or(0);

        let taste_pending_count = Preference::query()
            .filter(Preference::status.eq("pending") & Preference::superseded_by.is_null())
            .count()
            .await
            .unwrap_or(0);

        let unreviewed_count = Note::query()
            .filter(Note::deleted_at.is_null())
            .filter(Note::source.eq("agent") & Note::reviewed_at.is_null())
            .count()
            .await
            .unwrap_or(0);

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            notes_count => notes_count,
            inbox_count => inbox_count,
            unreviewed_count => unreviewed_count,
            taste_pending_count => taste_pending_count,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
