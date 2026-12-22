-- A review session becomes an explorer holding the MR's checkout; the MR read from its worktree
-- says whose it is. `kind` now only mirrors whether a task is bound.

UPDATE sessions SET kind = 'explorer', review_project = NULL, review_iid = NULL
WHERE kind = 'review';
