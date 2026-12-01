---
name: resume
description: Sum up where this session stands and bring its plan up to date on the Overview. Use when the user asks for a resume, a summary of the session, where things stand, or what is left.
groove-label: resume
groove-hint: Sum up where this session stands and update its plan.
---

# Write the session's resume

Sum up where this session stands, and bring its plan up to date. Use the conversation
and what you already know. Do not read the whole codebase again.

1. `get_plan` — the summary and the steps as they stand now.
2. Write a summary of one or two sentences.
3. Tick each step the work finished: a commit, a passing check, a change in the
   conversation. Do not tick a step on a guess.
4. Add each step the work found and the plan lacks, before the step it must come
   before. Keep each step to a few words.
5. `start` the step the work goes on with.
6. Call `update_plan` once, with the summary and those ops.

Groove shows the plan on the Overview, and the user can undo your change. Say only one
line in the chat.
