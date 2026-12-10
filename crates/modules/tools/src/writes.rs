//! What the agent may change: git, the forge, the task's own rows, and its notes.

use crate::wording::{SUBJECT, TARGET_BRANCH};
use crate::{Tool, takes, task, text, worktree};

mod delivery;

/// One write that runs at once, with no review.
fn write(name: &'static str, description: &str, schema: serde_json::Value) -> Tool {
    Tool {
        name,
        description: description.to_string(),
        schema,
        writes: true,
        verb: "write",
        subject: &[],
    }
}

pub(crate) fn all() -> Vec<Tool> {
    let mut out = git();
    out.extend(delivery::forge());
    out.push(delivery::comment());
    out.extend(delivery::threads());
    out.extend(repos());
    out.extend(rows());
    out
}

fn git() -> Vec<Tool> {
    vec![
        write(
            "git_commit",
            "Commit what is STAGED, and only that. Stage first and stage deliberately: \
             `git add <paths>` for some files, `git add -A` for everything including new \
             ones. Nothing staged is an error, never a commit of everything.",
            takes(
                &["worktree_id", "message"],
                vec![
                    worktree(),
                    (
                        "message",
                        text(format!(
                            "{SUBJECT} Body optional: why, not what. No file lists."
                        )),
                    ),
                ],
            ),
        ),
        write(
            "git_push",
            "Push the branch to its own name on origin.",
            takes(&["worktree_id"], vec![worktree()]),
        ),
        write(
            "git_pull",
            "Pull from origin, fast-forward only.",
            takes(&["worktree_id"], vec![worktree()]),
        ),
    ]
}

fn repos() -> Vec<Tool> {
    vec![add_repo(), add_worktree()]
}

fn add_repo() -> Tool {
    write(
        "add_task_repo",
        "Attach a repo to your task and make its worktree. The repo must already be \
             cloned locally — call list_repos first; this tool cannot clone.",
        takes(
            &["repo"],
            vec![
                (
                    "repo",
                    text("Slug (group/path/project) or project name from list_repos."),
                ),
                task(),
                (
                    "branch",
                    text("Branch for the new worktree. Defaults to the task branch."),
                ),
                ("target_branch", text(TARGET_BRANCH)),
            ],
        ),
    )
}

fn add_worktree() -> Tool {
    write(
        "add_task_worktree",
        "Check out ANOTHER branch of a repo your task already has, as a second worktree \
             beside the first. Use add_task_repo for a repo the task does not have yet.",
        takes(
            &["branch"],
            vec![
                (
                    "branch",
                    text(
                        "Must differ from the ones already checked out; include the task \
                              id so it stays traceable.",
                    ),
                ),
                (
                    "repo",
                    text(
                        "Project name from get_active_task. Only needed where the \
                                   task has more than one repo.",
                    ),
                ),
                task(),
                ("target_branch", text(TARGET_BRANCH)),
            ],
        ),
    )
}

fn rows() -> Vec<Tool> {
    vec![
        write(
            "log_task_hours",
            "Hand the source the hours the clock measured and has not told it about.",
            takes(&[], vec![task()]),
        ),
        write(
            "finish_task",
            "Close the task: every worktree merged or closed, and the source told.",
            takes(&[], vec![task()]),
        ),
        write(
            "bind_task",
            "Bind a task to this session, which has none: a Notion page or a GitHub \
             issue. The session keeps its id, its repos, its worktrees and this \
             conversation. Groove never files the task itself.",
            takes(
                &["task"],
                vec![(
                    "task",
                    text("The task's URL, as its source shows it, or its id."),
                )],
            ),
        ),
    ]
}
