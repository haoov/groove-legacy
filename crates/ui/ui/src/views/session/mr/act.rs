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
    /// A pipeline job's log opened in the tab, by its id and its name.
    OpenJob(String, String),
    CloseJob,
}
