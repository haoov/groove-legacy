//! A session's plan: its steps and RESUME's summary, gone with the session.

use groove_types::{Author, Plan, SessionId, Step, Summary, Timestamp};

use crate::{Result, Store};

type PlanRow = (
    Option<String>,
    Option<i64>,
    Option<i64>,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
);

impl Store {
    /// The plan written over the one before.
    pub async fn write_plan(&self, id: &SessionId, plan: &Plan) -> Result<()> {
        let summary = plan.summary.as_ref();
        let json = |steps: &Vec<Step>| serde_json::to_string(steps).unwrap_or_default();
        let by = plan
            .edited
            .map(|(by, _)| serde_json::to_string(&by).unwrap_or_default());
        sqlx::query(
            "INSERT INTO session_plans
                (session_id, summary, written_at, turns, steps, edited_by, edited_at, before)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(session_id) DO UPDATE SET
                summary = excluded.summary, written_at = excluded.written_at,
                turns = excluded.turns, steps = excluded.steps,
                edited_by = excluded.edited_by, edited_at = excluded.edited_at,
                before = excluded.before",
        )
        .bind(id.as_str())
        .bind(summary.map(|one| one.text.clone()))
        .bind(summary.map(|one| one.written_at.seconds()))
        .bind(summary.and_then(|one| one.turns).map(i64::from))
        .bind(json(&plan.steps))
        .bind(by)
        .bind(plan.edited.map(|(_, at)| at.seconds()))
        .bind(plan.before.as_ref().map(json))
        .execute(self.db.pool())
        .await?;
        Ok(())
    }

    /// The session's plan; an empty one before anything was written.
    pub async fn plan_of(&self, id: &SessionId) -> Result<Plan> {
        let row: Option<PlanRow> = sqlx::query_as(
            "SELECT summary, written_at, turns, steps, edited_by, edited_at, before
             FROM session_plans WHERE session_id = ?",
        )
        .bind(id.as_str())
        .fetch_optional(self.db.pool())
        .await?;
        Ok(row.map(planned).unwrap_or_default())
    }
}

fn planned((summary, written_at, turns, steps, by, at, before): PlanRow) -> Plan {
    let steps_of = |text: &str| serde_json::from_str::<Vec<Step>>(text).unwrap_or_default();
    let summary = summary.zip(written_at).map(|(text, at)| Summary {
        text,
        written_at: Timestamp::new(at),
        turns: turns.and_then(|one| u32::try_from(one).ok()),
    });
    let by = by.and_then(|one| serde_json::from_str::<Author>(&one).ok());
    Plan {
        summary,
        steps: steps_of(&steps),
        edited: by.zip(at.map(Timestamp::new)),
        before: before.as_deref().map(steps_of),
    }
}
