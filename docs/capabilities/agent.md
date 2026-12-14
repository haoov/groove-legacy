# Agent

Run one agent per session, see what each does, and approve what it writes. Surface: the
rail, as [../design.md](../design.md#rail--mid-scope) draws it.

## Multi-agent

**An agent runs only while it has work.** Opening a session starts no agent: the first words
the agent is told start it, from the prompt, a skill, a resume or a session started on a
task. An agent idle or done for 15 minutes, with nothing waiting on the user, is ended. Its
conversation stays on screen, read from its transcript, and the next start resumes the same
thread with the model the user picked. Enforced by
`opening_an_explorer_adds_a_row_and_its_agent_starts_on_its_first_words`,
`an_agent_idle_too_long_is_ended_and_a_busy_one_is_not`,
`resume_wakes_a_sleeping_agent_and_waits_on_it` and
`an_ended_agent_forgets_its_conversation_and_a_sleeping_one_keeps_it`.

**One status per session's agent**, read from its stream and its exit:

| Status | From | Until |
|---|---|---|
| working | words sent to the agent; an answered ask | the turn ends |
| asking | the stream asks to run a tool | the ask is answered |
| done, unseen | the turn ends | the session is selected on the rail |
| idle | at start; done and seen | the next words |
| exited | the agent's process exits non-zero | its next start |
| error | a failed action on the session | the next one that succeeds |

Enforced by `an_ask_waits_on_the_user_and_its_answer_sets_the_agent_working_again` and
`a_withdrawn_ask_goes_and_a_turn_s_end_clears_the_rest_and_settles_the_agent`.

The done row says what changed since the user last looked: commits and files, from git.

**Attention class**, from the status: needs you — asking, an ask, exited, error; act when
you look — done unseen; moving — working; quiet — idle. Colour and motion follow
[../design.md](../design.md#rules).

**Only a cluster write waits, as an [ask](../glossary.md#ask)**, shown on its rail row:
`kube_patch`, `kube_delete`, `kube_exec` and `argo_sync` from the agent, and the user's own
YAML edit. The user's restart, scale, delete and sync ask in a popup. Every other write the
agent sends runs as it arrives. Enforced by
`a_write_runs_at_once_and_answers_its_agent`.

## MCP tools

**A tool is a controller function.** A read answers from the state; a write runs, and a
cluster write blocks the call until the user decides.

**`update_plan` changes only Groove's own state**, the session's plan: steps added before another or at the end,
ticked, started, edited, moved or removed, all or none. `get_plan` reads it. Enforced by
`the_plan_is_read_and_changed_with_no_human_deciding_and_write_resume_is_gone` and
`update_plan_adds_a_step_before_another_and_keeps_the_plan_in_the_store`.

**Scoped to the session.** The tool server's URL carries the session id, and every tool
takes that session as its default.

**The tool descriptions are the one source** of how the agent writes. The core prompt and
the skills point to the tools; they never restate them.

**The agent reads a cluster only through Groove.** It never runs `kubectl` itself: the
launch denies it in Bash, sets `KUBECONFIG` to `/dev/null` and denies reads of `~/.kube`. Of `helm` it runs only `helm template`. The launch denies every
other `helm` subcommand, alias and writing plugin, and a flag before the subcommand. The agent
reads through the `kube` tool. Groove checks the arguments, then runs the binary with no shell. A read names a context the
session holds and a namespace it holds, takes only read verbs and flags, and never prints
a secret's data. Attaching or letting go of a cluster is a write.

**Every Bash command of the agent runs sandboxed.** The launch turns Claude Code's sandbox
on and refuses to start without it. A command reads nothing under `~/.kube`,
`~/.config/argocd` or `~/.aws`, and reaches only GitHub, crates.io, npm and the hosts the config lists in `sandbox_hosts`. Enforced by `the_agent_s_commands_run_sandboxed_away_from_cluster_credentials`.

**The agent charts metrics through Groove, and asks nobody.** `chart_add`, `chart_read`,
`chart_remove` and `chart_range` are reads. `chart_read` answers numbers, not pixels: each
series' min, max, last value and trend, then the session's pushes and cluster writes in the
range. A context with no metrics service is refused. Enforced by
`the_agent_adds_a_chart_and_reads_it_back_without_asking_the_user` and
`a_chart_on_a_context_with_no_metrics_service_is_refused`.

**The agent writes to a cluster only through `kube_patch`, `kube_delete`, `kube_exec` and `argo_sync`.** Groove reads
the object, tries the patch or the delete on that version with a server dry run, and queues
it with the diff of the object's YAML; a delete shows the whole object going. It waits for
the user. Once approved, it lands on the version shown, and an
object that moved since is refused. Enforced by
`a_patch_waits_with_its_diff_and_lands_once_approved`,
`a_delete_waits_with_the_object_going_and_lands_on_the_version_shown` and
`an_object_that_moved_before_the_approval_is_not_overwritten`.

**An Argo CD sync waits with its drift and runs only on the drift shown.** `argo_sync`
reads what differs, kept to the resources it names and to what a sync without prune
applies, and queues it as a cluster write. Once approved, Groove reads the drift again
and refuses the sync when it moved. A hub not held, or read-only, refuses it first.
Enforced by `a_read_only_hub_refuses_the_agent_s_sync_before_it_waits` and
`a_hub_the_session_does_not_hold_refuses_the_agent_s_sync`.

**The agent runs a command in a pod only through `kube_exec`.** It names the pod, its
container and the command as an argument list; Groove runs `kubectl exec` with no shell,
no terminal and no input, 60 seconds unless the agent asks up to 300. The command waits for
the user as a cluster write does, shown on the Diff as a shell file, and a context set
read-only refuses it. A character that does not print
shows escaped. The answer is its output, cut at 32 KiB, then its stderr; at its timeout
kubectl stops, and the answer says the command may still run in the pod. Enforced by
`a_command_waits_with_what_it_runs`,
`a_read_only_context_refuses_a_command_before_it_waits`,
`a_command_runs_in_its_pod_s_container_after_a_double_dash` and
`what_does_not_print_shows_escaped`.

**The agent proposes a command for the user's terminal with `propose_command`.** The answer
comes at once and nothing runs; the user runs it or edits it from its card, and its output
comes back as their message. Enforced by
`a_proposed_command_is_answered_at_once_and_nothing_runs`.

## Conversation

**Read from the transcript, never stored.** The transcript's path comes from the session's id;
Groove follows it from the agent's start as it grows, and a new transcript starts the conversation again. The agent
runs headless, and a message sent from Groove's prompt goes over its stream. A pasted message shows as
the user's; one typed while the agent works waits until its turn takes it. A record kind Groove does not know is skipped.
Enforced by `a_started_agent_follows_its_own_transcript_before_it_is_written`,
`a_new_transcript_starts_the_conversation_again_and_the_old_one_is_not_heard`,
`a_pasted_prompt_and_one_typed_while_the_agent_works_are_heard`,
`a_message_typed_while_the_agent_works_waits_until_its_turn_takes_it` and
`a_record_kind_groove_does_not_know_is_skipped`.

## Activity

**The timeline holds what a session did to its own work**: git — commit, push, pull; the
forge — an MR opened, written again, merged or closed, a CI result, a review, a thread opened;
repos and worktrees; the agent's cluster reads; each cluster write that lands, the user's or
the agent's, as its target and the fields it set, never their values; and the agent's turns, so the feed can say when
it worked.

**It does not hold the tools the agent ran on files.** A write or a shell command is the
agent's status, which the rail shows live, not its history.

A stored kind this version does not know is skipped rather than guessed at.

## Core prompt

**Passed per launch, never stored in the conversation.** It names the session and the
rules; its cluster-write rule reads "A cluster write waits for a human".

## Skills

Core skills (`groove`), the user's own (`user`), and the team's (see
[../shared.md](../shared.md)). The agent reads and writes its own skills through tools.
A worktree row's state names the skill that fits it, and its
button sends that skill.

**A skill says whether a bound task offers it.** Its `groove-task` is `bound` or `unbound`;
with none, every session offers it. Enforced by `a_skill_says_whether_a_bound_task_offers_it`.

**A skill can act on a Kubernetes resource.** Its `groove-resources` lists the kinds it acts
on, `*` for every one. It then leaves the session's menus and stands on the right-click of a
resource's row of those kinds, in the list or in an Application, sent with the resource's
context, namespace, kind and name.

## Shared skills and knowledge

As [../shared.md](../shared.md) describes them.
