-- Where each chart stands on its session's grid, as JSON; none places it at the first free cells.
ALTER TABLE session_charts ADD COLUMN place TEXT;
