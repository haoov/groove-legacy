---
name: resume
description: Sum up where this session stands and write it on the session's Overview. Use when the user asks for a resume, a summary of the session, where things stand, or what is left.
groove-label: resume
groove-hint: Sum up where this session stands.
---

# Write the session's resume

Sum up where this session stands. Use the conversation and what you already know.
Do not read the whole codebase again.

1. Write a summary of one or two sentences.
2. List what is finished under `done`.
3. List what waits on the user under `needs_you`: a question, a failing check, an MR
   thread to answer, an approval. Leave it empty when nothing waits.
4. Write the next step under `next`: one item, or a short list.
5. Keep each item to a few words.
6. Call `write_resume` once, with the four parts.

Groove shows the resume on the Overview. Say only one line in the chat.
