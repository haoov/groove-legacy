-- What a session's agent last wrote of where the session stands, one a session.
CREATE TABLE session_resumes (
    session_id  TEXT PRIMARY KEY REFERENCES sessions(id)
                  ON DELETE CASCADE ON UPDATE CASCADE,
    summary     TEXT NOT NULL,
    -- One item a line.
    done        TEXT NOT NULL,
    needs_you   TEXT NOT NULL,
    next        TEXT NOT NULL,
    written_at  INTEGER NOT NULL,
    turns       INTEGER
);
