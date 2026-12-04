# Sessions

Keep a task's repos, worktrees and agent together. Surface: the session's `OVERVIEW` and
`AGENT` modes, as [../design.md](../design.md#session--small-scope) draws them.

One kind of session on one provisioning path: a [task](../glossary.md#task) is bound to it,
or none yet. [Explorer](../glossary.md#explorer) and [review](../glossary.md#review) name
what a session with no task holds.

**A task is bound in place.** `bind_task` binds a task to a session that has none: its row
takes the task and its title, and an `explorer/` branch takes the task's name. The id, the
conversation and the running agent stay. A failed move puts every worktree back. Enforced by
`an_explorer_bound_keeps_its_id_and_its_agent_and_renames_its_branch` and
`a_move_that_fails_leaves_the_explorer_and_its_branch_as_they_were`.

## Repos management

**A clone is never written to.** Worktrees are cut from it, and `git fetch` refreshes it
before each cut. A repo the pool lacks is cloned into it.

## Worktrees management

**One worktree a repo a session**, on a branch Groove names from the task, cut from a
source branch and measured against a target branch. Both pickers list `origin`'s heads.

**Closing is not deleting.** A closed session keeps its worktrees, its repos and its row.
It leaves the rail and stays in the board's Live list; picking it there puts it back
on the rail with its agent. Only `session.delete` takes it away.

**Taking a worktree away never loses work by itself.** Uncommitted changes refuse it, and so
do commits origin lacks, unless the worktree's MR merged: the forge holds them then, squashed
or not. *Force close worktree* takes it away whatever it holds.

**A review tracks the MR's own branch** rather than cutting one. Its id comes from the
project and the MR number, so opening the same MR again finds the session it already has.
Someone else's MR, as its forge reads it or as the review queue names its branch, makes a
worktree foreign: the rail tags the session
`MR` or `PR`, the Diff opens on the whole change, and the palette offers the verdict.

## Clusters management

**A session holds cluster and namespace pairs, as it holds repos.** It attaches only a
context Groove knows, from Settings › Clusters, from the context panel or the palette, and
the user attaches the whole cluster. A pair names one namespace; no namespace is the whole
cluster, which replaces that context's namespaces; a namespace, which the agent can ask
for, replaces a cluster held whole. The namespace panel picks what the list shows and
holds nothing. The pairs stay with the session across restarts and go with it.

**A write lands only where the session holds.** An object in a namespace needs that
namespace or the whole cluster; an object outside the namespaces needs the whole cluster.
A name or a namespace that holds a path or a query is refused, and a write reaches the
object or its scale, no other part. Enforced by
`a_session_on_one_namespace_writes_there_and_nowhere_else` and
`a_name_that_steps_out_of_its_path_or_a_part_groove_does_not_write_is_refused`.

## Graphs

**A session charts its metrics on one panel.** A [chart](../glossary.md#chart) is one PromQL query on one or more
contexts the session holds. Groove reads each context's Prometheus or Thanos through the
API server's service proxy, as the user, never through `kube_exec`. The charts and their
range stay with the session across restarts, each chart at its cells on the panel's grid.
A new chart takes the first free cells; the agent may give its width and height. Enforced by
`the_charts_and_their_one_range_stay_with_the_session`,
`a_session_s_charts_and_their_range_stay_until_removed` and
`a_service_answers_through_the_api_server_s_proxy_with_its_query`.

**Every chart of a session shows one range.** The range is hours back from now, read again
every 30 s, or a fixed window, read once. Enforced by
`a_range_takes_about_three_hundred_points_whatever_its_span` and `a_fixed_window_is_read_once`.

**A read costs the cluster little.** The panel reads only while the Graphs mode shows, one read at a
time a chart and context, and only the new points after the first read. A failed read backs
off from 10 s to 5 min. A query the service refuses waits for an edit. Enforced by
`the_panel_reads_each_chart_once_until_its_next_refresh`,
`a_live_chart_is_read_once_at_a_time_then_only_for_its_tail` and
`a_failed_read_backs_off_and_a_refused_query_waits_for_an_edit`.

**A query asks for what the panel can draw.** About 300 points a series, a 20 s timeout, at
most 20 series a context, those that reach highest, and downsampled data past two days. Enforced by
`a_range_query_asks_about_three_hundred_points_and_keeps_the_finite_ones`,
`a_long_range_reads_downsampled_data_and_the_series_stop_at_the_cap` and
`past_the_cap_the_series_that_reach_highest_are_kept_highest_first`.

**An alert's child starts with the alert's chart.** Groove reads the expression from the
`g0.expr` of the alert's graph link, on the alert's cluster. Enforced by
`an_alert_s_child_starts_with_a_chart_of_its_expression` and
`an_alert_s_graph_link_gives_up_its_expression`.

## Maintenance tasks

**The user marks a task as [maintenance](../glossary.md#maintenance-task) in Groove**, from the palette; nothing reads it off the
title. Only a task is marked. Enforced by `only_a_task_is_marked_as_maintenance`.

**Only a maintenance task spawns [children](../glossary.md#child-session).** A child is an explorer whose agent starts from
the parent's brief, and the brief is all it gets. The agent spawns with `spawn_session`, the
user from the palette. Enforced by `a_task_not_marked_as_maintenance_spawns_no_child` and
`a_maintenance_task_spawns_a_child_beside_it_and_remembers_it`.

**A child keeps its parent**, a task bound or not; a parent deleted leaves it without
one. Enforced by `a_child_bound_to_a_task_keeps_its_parent` and
`a_deleted_parent_leaves_its_children_without_one`.

**A maintenance task reads the Platform team's firing alerts** from incident.io's API, at the
interval Settings › Alerts gives. incident.io filters them on the `Team` attribute's Platform entry, whose
ids Groove holds. The key is the one `inc auth login` left: Groove asks `inc` for it and stores
none, and the agent never runs `inc`. Settings › Alerts shows that login as the last read found
it, and its *log in* runs `inc auth login` on Settings' terminal. The config names the attributes read as cluster,
namespace, priority and environment. Enforced by
`a_task_marked_as_maintenance_reads_the_firing_alerts`,
`incident_io_is_asked_for_the_platform_team_s_firing_alerts_alone`, `a_read_follows_every_page` and
`alerts_show_the_inc_login_and_its_poll_and_log_in_runs_inc_auth_login`.

**An alert has one child.** Investigate opens the child the alert already has, or spawns one:
the alert as its brief, `groove:investigate` started, the alert's cluster and namespace attached
when Settings knows the cluster. Enforced by
`investigate_spawns_one_child_per_alert_on_the_alert_s_cluster`,
`an_alert_on_a_cluster_groove_does_not_know_attaches_none` and
`a_task_remembers_one_child_per_alert`.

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
`resume_with_no_agent_running_says_so_and_waits_on_nothing`,
`resume_s_summary_ends_the_wait_and_its_change_to_the_steps_undoes` and
`a_session_keeps_its_plan_with_resume_s_undo_and_lets_it_go_with_itself`.

A worktree row joins its git status to its MR. Its skill button sends the skill that
fits the row's state, with `agent.send_skill`. Finish is a palette row.

A maintenance task adds its children, each with its agent's state or `closed`.
Enforced by `a_maintenance_task_lists_its_children` and `a_task_not_marked_shows_no_children`.

The clusters name what is attached and nothing else: each context once, in its hue, its
namespaces under it. No health, no counts. A session with none has no clusters section.

A maintenance task's firing alerts are read and kept, and none is drawn yet.

## Agent session

**The pane draws the agent's conversation**; the agent runs headless, and `alt+a` opens
Groove's own prompt over the window. A skill is sent from the prompt's `/` or from the palette.
Auto-approve is a setting. An ask stands on the rail row and at the conversation's foot.

**Skills are scoped per launch**: the `/` offers and the palette list exactly what this agent
was started with. A skill saved later shows after a reload, from the palette.
