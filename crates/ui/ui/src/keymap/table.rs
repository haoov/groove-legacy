//! The actions, in the order Settings lists them, each with its defaults.

use super::Ring;

pub use super::action::Action;

/// One action as the keymap knows it.
pub struct Spec {
    pub action: Action,
    /// What the config file keys its chords by.
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub ring: Ring,
    pub defaults: &'static [&'static str],
}

const fn spec(
    action: Action,
    (id, label, group): (&'static str, &'static str, &'static str),
    ring: Ring,
    defaults: &'static [&'static str],
) -> Spec {
    Spec {
        action,
        id,
        label,
        group,
        ring,
        defaults,
    }
}

/// A region the keys go to, in the Panes group.
/// An open file's or object's tab, while the middle has the keys.
const fn opened(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "Panes"), Ring::Code, chords)
}

/// An action on the focused pane's content, in the Code group.
const fn code(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "Code"), Ring::Code, chords)
}

const fn general(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "General"), Ring::App, chords)
}

const fn pane(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "Panes"), Ring::App, chords)
}

use Action as A;
use Ring::{App, Code, List, Terminal};

pub const TABLE: [Spec; 62] = [
    general(
        A::Palette,
        ("palette.open", "Groove's `:` line"),
        &["alt+shift+;"],
    ),
    general(
        A::FindLine,
        ("finder.open", "Groove's `?` line"),
        &["alt+shift+/"],
    ),
    general(A::Settings, ("settings.open", "settings"), &["alt+,"]),
    general(A::Board, ("board.toggle", "board"), &["alt+b"]),
    general(A::FindFile, ("palette.files", "find a file"), &["alt+f"]),
    spec(
        A::NewExplorer,
        ("session.open_explorer", "new explorer", "Sessions"),
        App,
        &["alt+shift+n"],
    ),
    spec(
        A::CloseSession,
        ("session.close", "close session", "Sessions"),
        App,
        &["alt+shift+q"],
    ),
    spec(
        A::NextSession,
        ("session.next", "next session", "Sessions"),
        App,
        &["alt+shift+down"],
    ),
    spec(
        A::PreviousSession,
        ("session.previous", "previous session", "Sessions"),
        App,
        &["alt+shift+up"],
    ),
    pane(
        A::FocusLeft,
        ("pane.left", "pane to the left"),
        &["alt+shift+left"],
    ),
    pane(
        A::FocusRight,
        ("pane.right", "pane to the right"),
        &["alt+shift+right"],
    ),
    pane(A::SplitUnder, ("split.under", "split under"), &["alt+-"]),
    pane(A::ClosePane, ("split.close", "close pane"), &["alt+x"]),
    pane(
        A::SplitBeside,
        ("split.beside", "split beside"),
        &["alt+|", "alt+shift+\\"],
    ),
    pane(
        A::HalfLeft,
        ("split.left", "half to the left"),
        &["alt+shift+h"],
    ),
    pane(A::HalfDown, ("split.down", "half below"), &["alt+shift+j"]),
    pane(A::HalfUp, ("split.up", "half above"), &["alt+shift+k"]),
    pane(
        A::HalfRight,
        ("split.right", "half to the right"),
        &["alt+shift+l"],
    ),
    pane(A::FocusRail, ("pane.rail", "the rail"), &["alt+r"]),
    pane(A::FocusAgent, ("pane.agent", "agent line"), &["alt+a"]),
    pane(A::TerminalInput, ("pane.terminal", "terminal"), &["alt+t"]),
    pane(
        A::FocusWorkspace,
        ("pane.workspace", "the middle"),
        &["alt+o"],
    ),
    pane(
        A::FocusSidebar,
        ("pane.sidebar", "the sidebar: open, focus, fold"),
        &["alt+e"],
    ),
    pane(
        A::ResizeLeft,
        ("pane.narrower", "boundary left"),
        &["ctrl+alt+h"],
    ),
    pane(
        A::ResizeRight,
        ("pane.wider", "boundary right"),
        &["ctrl+alt+l"],
    ),
    pane(A::ResizeUp, ("pane.taller", "boundary up"), &["ctrl+alt+k"]),
    pane(
        A::ResizeDown,
        ("pane.shorter", "boundary down"),
        &["ctrl+alt+j"],
    ),
    pane(A::NextTab, ("tab.next", "next view of the tab"), &["alt+]"]),
    pane(
        A::PreviousTab,
        ("tab.previous", "previous view of the tab"),
        &["alt+["],
    ),
    opened(
        A::CloseOpen,
        ("open.close", "close the open tab"),
        &["ctrl+w"],
    ),
    opened(
        A::NextOpen,
        ("open.next", "next open tab"),
        &["ctrl+tab", "ctrl+pagedown"],
    ),
    opened(
        A::PreviousOpen,
        ("open.previous", "previous open tab"),
        &["ctrl+shift+tab", "ctrl+pageup"],
    ),
    pane(A::Overview, ("tab.overview", "overview tab"), &["alt+1"]),
    pane(A::AgentTab, ("tab.agent", "agent tab"), &["alt+2"]),
    pane(A::Diff, ("tab.change", "change tab"), &["alt+3"]),
    pane(A::Files, ("tab.files", "files view"), &[]),
    pane(A::MrTab, ("tab.forge", "forge view"), &[]),
    pane(
        A::Resources,
        ("tab.resources", "kubernetes tab"),
        &["alt+4"],
    ),
    pane(A::GraphsTab, ("tab.graphs", "graphs tab"), &["alt+5"]),
    pane(
        A::SelectNamespace,
        ("resources.select_namespace", "find a cluster"),
        &["alt+n"],
    ),
    pane(
        A::SelectKind,
        ("resources.select_kind", "pick a kind"),
        &["alt+k"],
    ),
    pane(
        A::SelectWorktree,
        ("session.select_worktree", "pick a worktree"),
        &["alt+w"],
    ),
    pane(
        A::SelectSession,
        ("session.select", "pick a session"),
        &["alt+s"],
    ),
    pane(
        A::Terminals,
        ("terminals.toggle", "drawer or middle"),
        &["alt+'"],
    ),
    pane(
        A::NewTerminal,
        ("terminals.new", "new terminal"),
        &["alt+shift+'"],
    ),
    pane(
        A::Reload,
        ("workspace.load", "reload the workspace"),
        &["alt+shift+r"],
    ),
    spec(
        A::ListDown,
        ("list.down", "down a list", "Lists"),
        List,
        &["ctrl+j"],
    ),
    spec(
        A::ListUp,
        ("list.up", "up a list", "Lists"),
        List,
        &["ctrl+k"],
    ),
    code(A::Save, ("editor.save", "save"), &["ctrl+s"]),
    code(
        A::Hover,
        ("editor.hover", "what the servers say here"),
        &["ctrl+k"],
    ),
    spec(
        A::Complete,
        (
            "editor.complete",
            "what the servers offer to type here",
            "Code",
        ),
        Code,
        &["ctrl+space"],
    ),
    code(A::Undo, ("editor.undo", "undo"), &["ctrl+z"]),
    code(
        A::Redo,
        ("editor.redo", "redo"),
        &["ctrl+shift+z", "ctrl+y"],
    ),
    code(
        A::SelectAll,
        ("editor.select_all", "select all"),
        &["ctrl+a"],
    ),
    code(A::Copy, ("editor.copy", "copy"), &["ctrl+c"]),
    code(A::Cut, ("editor.cut", "cut"), &["ctrl+x"]),
    code(A::Paste, ("editor.paste", "paste"), &["ctrl+v"]),
    code(
        A::Find,
        ("find.open", "find in the file or the list"),
        &["ctrl+f"],
    ),
    code(A::FindNext, ("find.next", "next match"), &["enter"]),
    code(
        A::FindPrevious,
        ("find.previous", "previous match"),
        &["shift+enter"],
    ),
    spec(
        A::TerminalCopy,
        ("terminal.copy", "copy", "Terminals"),
        Terminal,
        &["ctrl+shift+c"],
    ),
    spec(
        A::TerminalPaste,
        ("terminal.paste", "paste", "Terminals"),
        Terminal,
        &["ctrl+shift+v"],
    ),
];
