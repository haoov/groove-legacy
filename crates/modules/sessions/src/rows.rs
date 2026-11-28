//! The `sessions` table as SQLite holds it, and the session it reads back as.

use groove_types::{ExternalId, Session, SessionId, Timestamp};

/// A `sessions` row as SQLite holds it.
#[derive(sqlx::FromRow)]
pub(crate) struct SessionRow {
    pub id: String,
    pub title: String,
    pub external_id: Option<String>,
    pub created_at: i64,
}

impl From<SessionRow> for Session {
    fn from(row: SessionRow) -> Self {
        Session {
            id: SessionId::new(row.id),
            title: row.title,
            task: row.external_id.map(ExternalId::new),
            created_at: Timestamp::new(row.created_at),
        }
    }
}
