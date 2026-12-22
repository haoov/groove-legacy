//! What a button of the MR tab asks: a thread shown, answered, resolved or deleted, a fix sent.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MrAct {
    Show(String),
    Reply(String),
    Resolve(String, bool),
    /// One of the user's own notes, by its thread and its id.
    Edit(String, String),
    /// One of the user's own notes, by its id.
    Delete(String),
    FixNotes,
    FixCi,
    /// The review draft's verdict picked.
    Verdict(groove_types::ReviewVerdict),
    /// A part of the review draft opened to be written again.
    Redraft(crate::views::session::Drafted),
    /// A finding taken out of the draft, by its place.
    DropFinding(usize),
    /// A finding's line opened on `DIFF`.
    ShowAt(String, u32),
    /// The draft posted as one review.
    Post,
    /// The agent sent co-review again, aimed at this MR.
    Review,
    /// The agent asked to open an MR for the worktree's branch.
    Create,
    /// A pipeline job's log opened in the tab, by its id and its name.
    OpenJob(String, String),
    CloseJob,
    /// One section of the job's log shown, or all of it.
    JobSection(Option<usize>),
}
