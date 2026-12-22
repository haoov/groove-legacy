---
name: co-review
description: Review an MR and draft the review for the user to post — a verdict, what it says, and the real problems in it, each on its line. Use when the user asks you to review this MR or PR, look over someone else's change, do a code review, or say what is wrong with it.
groove-task: unbound
groove-label: co-review
groove-hint: Draft the review of this MR.
---

# Co-review this MR

An argument, when given, is the URL of the MR to review.

1. `get_active_task` — the worktree that holds the MR.
2. `get_task_diff` — the whole change. `get_mr_threads` — what others already
   said; do not say it again.
3. Say in the chat what the MR does and why, with context on the components it
   touches.
4. `write_review` once, for that worktree:
   - `verdict`: `approve`, `comment` or `request_changes`.
   - `says`: a few sentences, what the review thinks as a whole.
   - `findings`: one a real problem — bugs, broken edge cases, security
     problems, breaking changes — on the line of the new side it is about, its
     body a Conventional Comment with its decoration.

Skip style nits and anything you would phrase as "consider…". A review with three
real findings beats one with thirty. Never post: the user edits the draft and posts
it from the MR tab.
