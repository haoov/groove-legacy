//! What a session's agent last wrote of where it stands.

use groove_types::{Resume, SessionId, Timestamp};

use crate::{Result, Store};

impl Store {
    /// The resume written over the one before.
    pub async fn write_resume(&self, id: &SessionId, resume: &Resume) -> Result<()> {
        sqlx::query(
            "INSERT INTO session_resumes
                (session_id, summary, done, needs_you, next, written_at, turns)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(session_id) DO UPDATE SET
                summary = excluded.summary, done = excluded.done,
                needs_you = excluded.needs_you, next = excluded.next,
                written_at = excluded.written_at, turns = excluded.turns",
        )
        .bind(id.as_str())
        .bind(&resume.summary)
        .bind(resume.done.join("\n"))
        .bind(resume.needs_you.join("\n"))
        .bind(resume.next.join("\n"))
        .bind(resume.written_at.seconds())
        .bind(resume.turns.map(i64::from))
        .execute(self.db.pool())
        .await?;
        Ok(())
    }

    pub async fn resume_of(&self, id: &SessionId) -> Result<Option<Resume>> {
        let row: Option<ResumeRow> = sqlx::query_as(
            "SELECT summary, done, needs_you, next, written_at, turns FROM session_resumes
             WHERE session_id = ?",
        )
        .bind(id.as_str())
        .fetch_optional(self.db.pool())
        .await?;
        Ok(row.map(resumed))
    }
}

type ResumeRow = (String, String, String, String, i64, Option<i64>);

fn resumed((summary, done, needs_you, next, written_at, turns): ResumeRow) -> Resume {
    let lines = |text: String| Resume::items(text.lines().map(str::to_string));
    Resume {
        summary,
        done: lines(done),
        needs_you: lines(needs_you),
        next: lines(next),
        written_at: Timestamp::new(written_at),
        turns: turns.and_then(|one| u32::try_from(one).ok()),
    }
}
