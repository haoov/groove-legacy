-- The approval queue, the time log, the maintenance log and child sessions are gone.
DROP TABLE IF EXISTS pending_confirmations;
DROP TABLE IF EXISTS time_entries;
DROP TABLE IF EXISTS time_logs;
DROP TABLE IF EXISTS maintenance_log;

CREATE TABLE session_state_new (
    session_id            TEXT PRIMARY KEY REFERENCES sessions(id)
                            ON DELETE CASCADE ON UPDATE CASCADE,
    opened_at             INTEGER,
    seen_at               INTEGER,
    selected_worktree_id  TEXT REFERENCES worktrees(id) ON DELETE SET NULL,
    maintenance           INTEGER NOT NULL DEFAULT 0,
    section               TEXT NOT NULL DEFAULT 'active',
    rank                  INTEGER
);
INSERT INTO session_state_new
    (session_id, opened_at, seen_at, selected_worktree_id, maintenance, section, rank)
SELECT session_id, opened_at, seen_at, selected_worktree_id, maintenance, section, rank
FROM session_state;
DROP TABLE session_state;
ALTER TABLE session_state_new RENAME TO session_state;
