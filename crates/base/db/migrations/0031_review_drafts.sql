-- The review the agent drafted on someone else's MR, one a worktree, until it is posted.
CREATE TABLE review_drafts (
    worktree_id  TEXT PRIMARY KEY REFERENCES worktrees(id)
                   ON DELETE CASCADE ON UPDATE CASCADE,
    session_id   TEXT NOT NULL REFERENCES sessions(id)
                   ON DELETE CASCADE ON UPDATE CASCADE,
    verdict      TEXT NOT NULL,
    says         TEXT NOT NULL,
    -- The findings as a JSON list of { path, line, body }.
    findings     TEXT NOT NULL,
    written_at   INTEGER NOT NULL
);
