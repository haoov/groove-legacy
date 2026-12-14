# One action, end to end: `delivery.close_mr`

The user types `: mr close` on the command line and presses Enter. This page follows that
line through every layer of [architecture.md](architecture.md), to the line it leaves on the
feed. Each step names the file that does it.

```mermaid
sequenceDiagram
    participant W as winit (main thread)
    participant U as ui
    participant C as controllers
    participant P as tokio pool
    participant S as services → modules → exec
    W->>U: input(Enter)
    U-->>W: [Command::Delivery(CloseMr)]
    W->>C: dispatch(command, &mut AppState)
    C->>C: sync part: allows, poll.sent, state.begin(label)
    C->>P: spawn(job)
    P->>S: close_mr(repo, worktree), then the MR kept
    S-->>P: Result<Delivered>
    P-->>W: proxy.send_event(Continue(continuation))
    W->>C: continuation(&mut AppState)
    C->>C: state.end(job), poll.answered, took → timeline::log
    W->>U: view(&AppState) → Frame
```

## 1. Input becomes a command — `ui`

The binary receives the key in `crates/ui/groove/src/app/events.rs` and hands it to
`App::input` in `crates/ui/groove/src/app.rs`. That calls `groove_ui::input::handle`,
which returns the commands the key means. Ui never runs an action itself.

The `:` line holds `mr close`. `entered` in `crates/ui/ui/src/palette/line.rs` finds the
command whose words the line holds: `entries` in `crates/ui/ui/src/palette/mr.rs` lists it
while the selected worktree has an MR, carrying
`Command::Delivery(delivery::Command::CloseMr)`. `typed` in
`crates/ui/ui/src/input/keys/commanded.rs` returns it and gives the keys back to the shell.
The agent's `close_mr` tool ends in the same write. One action, one function, wherever it
starts.

## 2. Dispatch — `controllers`

`App::input` calls `dispatch` in `crates/controllers/controllers/src/command.rs` with
`&mut AppState`. That is the one match on `Command`: it calls `delivery::dispatch` in
`crates/controllers/controllers/src/delivery.rs`, which matches `Command::CloseMr` and calls
`mr::here` with `MrAct::Close`.

`here` reads the selected worktree from the `session` slice. With none selected it does
nothing. The command id, `delivery.close_mr`, comes from `Command::id` and is the same
string as the `:` command's id and the timeline label.

## 3. The sync part, then the job — `controllers`

`write` in `crates/controllers/controllers/src/delivery/mr.rs` runs on the main thread:

- `state.delivery.allows` refuses a write the MR's state forbids: closing needs an open MR.
- `state.delivery.poll.sent` holds the poll off this worktree while the write is out.
- `state.begin("closing the merge request")` marks a job the user waits on. The feed shows it at once.
- It builds a `Job`: an async block that owns copies of what it needs, never `AppState`.
- `spawner.spawn(job)` hands it to the tokio pool and returns. The main thread is free.

No IO has happened yet. `dispatch` never does IO.

## 4. The async part — `services`, `modules`, `base`

On the pool, the job calls `close_mr` in `crates/services/delivery/src/service.rs`. It reads
the MR the worktree holds from the database, then calls `Remote::close_mr` in
`crates/modules/forge/src/lib.rs`, which asks GitLab or GitHub to close it. The service keeps
what the forge answered, then returns it as `Delivered`. The job ends by returning its
`Continuation`: a closure that holds the result.

## 5. Back to the main thread — the binary

`TokioSpawner` in `crates/controllers/controllers/src/spawn.rs` delivers the continuation
to its sink. In the binary that sink is `Proxy` in `crates/ui/groove/src/main.rs`, which
sends `Message::Continue` through winit's `EventLoopProxy`. `user_event` in
`crates/ui/groove/src/app/events.rs` runs it with `&mut AppState`, then asks for a redraw.

In tests, `SyncSpawner` runs the job and keeps the continuation for `drain`. The same
controller code runs headless.

## 6. The continuation — `controllers`

The closure in `write` runs on the main thread:

- `state.end(job)` clears the pending mark.
- `state.delivery.poll.answered` lets the poll ask the forge about this worktree again.
- On success, `took` in `crates/controllers/controllers/src/delivery/poll.rs` stores the
  closed MR. For each change it notes, `timeline::log` in
  `crates/controllers/controllers/src/timeline.rs` spawns a job that writes the line to the
  database; its own continuation puts the line at the top of the feed.
- `asker.done` or `asker.failed` reports the result. From the `:` line, a failure goes to
  the feed. For the agent's `close_mr` tool, the agent hears it in words.

## 7. The frame — `ui`

The redraw calls `view(&AppState)`, which builds a new `Frame`. The MR tab reads the MR
again: it stands closed. Nothing in `ui` was told that the close succeeded. It reads the
state.

## The same close from the agent

The agent calls the `close_mr` tool. `mr` in
`crates/controllers/controllers/src/tools/write/forge.rs` calls the same `write` at once,
with `Asker::Agent`. From step 3 on, nothing differs.
