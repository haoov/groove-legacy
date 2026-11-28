---
name: bind-task
description: Bind a task to this session, an existing one or one filed from what the session found. Use when the user asks to bind a task, to turn the exploration into a task, to convert it, or to work what it found as a task.
groove-task: unbound
groove-label: bind a task
groove-hint: Bind a task and work it here.
---

# Bind a task to this session

An argument, when given, is the task to bind (its URL or id), or the source to file
at — `notion`, `github`.

1. Take the task the user names. When they name none, file one the way
   `groove:create-task` does — the template, then the task at its source.
2. `bind_task` with the task's URL or id. This session then works that task, with
   its repos, its worktrees and this conversation. An `explorer/` branch takes the
   task's name.
