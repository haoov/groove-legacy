# Sessions

Keep a task's repos, worktrees and agent together. Surface: the session's `OVERVIEW` and
`AGENT` modes, as [../design.md](../design.md#session--small-scope) draws them.

One kind of session on one provisioning path: a [task](../glossary.md#task) is bound to it,
or none yet. [Explorer](../glossary.md#explorer) and [review](../glossary.md#review) name
what a session with no task holds.

**A task is bound in place.** `bind_task` binds a task to a session that has none: its row
takes the task and its title, and an `explorer/` branch takes the task's name. The id and the
conversation stay; an agent at work keeps working. A failed move puts every worktree back. Enforced by
`an_explorer_bound_keeps_its_id_and_its_agent_and_renames_its_branch` and
`a_move_that_fails_leaves_the_explorer_and_its_branch_as_they_were`.

## Repos management

**A clone is never written to.** Worktrees are cut from it, and `git fetch` refreshes it
before each cut. A repo the pool lacks is cloned into it.

## Worktrees management

**One worktree a repo a session**, on a branch Groove names from the task, cut from a
source branch and measured against a target branch. Both pickers list `origin`'s heads.

**Closing is not deleting.** A closed session keeps its worktrees, its repos and its row.
It leaves the rail and stays in `? session`; picking it there puts it back
on the rail. Only `session.delete` takes it away.

**Taking a worktree away never loses work by itself.** Uncommitted changes refuse it, and so
do commits origin lacks, unless the worktree's MR merged: the forge holds them then, squashed
or not. *Force close worktree* takes it away whatever it holds.

**A review tracks the MR's own branch** rather than cutting one. Its id comes from the
project and the MR number, so opening the same MR again finds the session it already has.
Someone else's MR, as its forge reads it or as the review queue names its branch, makes a
worktree foreign: the rail tags the session
`MR` or `PR`, the Diff opens on the whole change, and `: mr` offers the verdict.

## Clusters management

**A session holds cluster and namespace pairs, as it holds repos.** It attaches only a
context Groove knows, from Settings › Clusters, from the context panel or `: cluster attach`, and
the user attaches the whole cluster. A pair names one namespace, or the whole cluster.
Attaching the whole cluster replaces that context's namespaces. Attaching a namespace
replaces a whole cluster held. The agent attaches namespaces only. The namespace panel picks what the list shows and
holds nothing. The pairs stay with the session across restarts and go with it.

**A write lands only where the session holds.** An object in a namespace needs that
namespace or the whole cluster; an object outside the namespaces needs the whole cluster.
A name or a namespace that holds a path or a query is refused, and a write reaches the
object or its scale, no other part. Enforced by
`a_session_on_one_namespace_writes_there_and_nowhere_else` and
`a_name_that_steps_out_of_its_path_or_a_part_groove_does_not_write_is_refused`.

## Overview

One overview for every session: the task on a
card with its body, then the repos with their worktree rows; its sidebar holds the task's
properties and the clusters it holds. An explorer has neither properties nor body.

**A session keeps a plan: its steps and RESUME's summary.** The user changes the steps on the
Overview, the agent through `update_plan`; the plan stays with the session, locally, until the
session is deleted. `session.resume` sends `/groove:resume` over the agent's stream, as the
prompt does, so it waits behind a turn at work. The skill calls `update_plan` once, with a
summary and the steps it ticked and added; `plan.undo` puts back the steps as they stood
before. The wait ends when the summary lands, on an interrupt, or when the agent ends.
`/groove:start-task` fills the first steps from the task's body. Enforced by
`resume_sends_the_skill_to_the_agent_and_waits_until_an_interrupt`,
`resume_wakes_a_sleeping_agent_and_waits_on_it`,
`resume_s_summary_ends_the_wait_and_its_change_to_the_steps_undoes` and
`a_session_keeps_its_plan_with_resume_s_undo_and_lets_it_go_with_itself`.

A worktree row joins its git status to its MR. Its skill button sends the skill that
fits the row's state, with `agent.send_skill`. Finish is `: task finish`.

The clusters name what is attached and nothing else: each context once, in its hue, its
namespaces under it. No health, no counts. A session with none has no clusters section.

## Agent session

**The pane draws the agent's conversation**; the agent runs headless, and `alt+a` opens
the agent's line at the command line's foot. A skill is sent from its `/`.
A cluster write asked stands on the rail row and on the Diff.

**Skills are scoped per launch**: the `/` offers list exactly what this agent
was started with. A skill saved later shows after `: agent reload`.
