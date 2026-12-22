-- A session's plan: its steps, which the user and the agent edit, and RESUME's summary.
CREATE TABLE session_plans (
    session_id  TEXT PRIMARY KEY REFERENCES sessions(id)
                  ON DELETE CASCADE ON UPDATE CASCADE,
    summary     TEXT,
    written_at  INTEGER,
    turns       INTEGER,
    -- The steps as a JSON list of { id, text, state, by }.
    steps       TEXT NOT NULL,
    edited_by   TEXT,
    edited_at   INTEGER,
    -- The steps before RESUME's last change, as JSON, while it can be undone.
    before      TEXT
);

INSERT INTO session_plans (session_id, summary, written_at, turns, steps)
SELECT session_id, summary, written_at, turns, '[]' FROM session_resumes;

DROP TABLE session_resumes;
