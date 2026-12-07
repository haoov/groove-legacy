//! The session opened for each alert of a maintenance task.

use groove_types::{AlertSession, SessionId};

use crate::{Result, Store};

/// An `alert_sessions` row as SQLite holds it.
#[derive(sqlx::FromRow)]
struct AlertRow {
    session_id: String,
    parent_id: String,
    dedup_key: String,
    title: String,
    priority: Option<String>,
    cluster: Option<String>,
    namespace: Option<String>,
}

impl From<AlertRow> for AlertSession {
    fn from(row: AlertRow) -> Self {
        AlertSession {
            session: SessionId::new(row.session_id),
            from: SessionId::new(row.parent_id),
            dedup_key: row.dedup_key,
            title: row.title,
            priority: row.priority,
            cluster: row.cluster,
            namespace: row.namespace,
        }
    }
}

impl Store {
    pub async fn remember_alert(&self, alerted: &AlertSession) -> Result<()> {
        sqlx::query(
            "INSERT INTO alert_sessions
                (session_id, parent_id, dedup_key, title, priority, cluster, namespace)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(alerted.session.as_str())
        .bind(alerted.from.as_str())
        .bind(&alerted.dedup_key)
        .bind(&alerted.title)
        .bind(&alerted.priority)
        .bind(&alerted.cluster)
        .bind(&alerted.namespace)
        .execute(self.db.pool())
        .await?;
        Ok(())
    }

    /// The sessions opened for the alerts of this one.
    pub async fn alert_sessions(&self, from: &SessionId) -> Result<Vec<AlertSession>> {
        let rows: Vec<AlertRow> = sqlx::query_as(
            "SELECT session_id, parent_id, dedup_key, title, priority, cluster, namespace
             FROM alert_sessions WHERE parent_id = ? ORDER BY rowid",
        )
        .bind(from.as_str())
        .fetch_all(self.db.pool())
        .await?;
        Ok(rows.into_iter().map(AlertSession::from).collect())
    }
}
