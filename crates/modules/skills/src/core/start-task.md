---
name: start-task
description: Start a task: read it, attach the repos it needs, survey what the branches already hold, fill the plan, then implement it locally. Use when the user asks to start a task, set it up, where to start, or to get going on it.
groove-task: bound
groove-label: start task
groove-hint: Read the task, fill its plan and implement it.
---

# Start the task

Orient, fill the plan, then implement. Stop only on a clear blocker or a question
whose answer changes the work. Everything stays local: no commit, no push, no MR. The
user reviews the work first.

1. `get_active_task` — the repos, worktrees and branches you have.
2. `get_task_body` — the ask, and any acceptance criteria. Say plainly when the
   body is thin. Do not invent requirements it does not state.
3. With no repos attached, add them now, before anything else: `list_repos` for the
   exact names, then `add_task_repo` for each one the body names. Say plainly when
   the body names no repo — guessing from the title attaches the wrong one — and
   when a repo is missing from `list_repos`, which means the user has to clone it
   first. Either one is a blocker: stop there.
4. `get_task_diff`, `get_commit_log`, and `get_mr_threads` where an MR is open —
   the branches may already carry work, so do not assume a blank slate. Tell
   real commits from dependency-bot noise, and treat an unresolved thread as
   part of the job.
   Skip this on a branch you created a moment ago; it has no history.
5. Read each worktree's `CLAUDE.md` or `AGENTS.md`. The work has to fit them.
6. Fill the plan with `update_plan`. Each item the body lists becomes a step, in its
   order and its words. Add the steps the work needs that the body does not list.
   Tick the steps the branches already finished. `start` the first open one.
7. Implement the steps in order. Keep the plan true as you go: `start` the step you
   work on, tick it once it is done, add a step before another when you find one.
8. End with a short summary: what you did, what is left, what the user should look
   at first.
