//! A command of a terminal whose output goes to the agent, written as a `shell` fence.

/// One command once it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellRun {
    pub line: String,
    pub exit: Option<i32>,
    /// How many lines it printed in all.
    pub lines: usize,
    /// Its last lines.
    pub output: String,
}

/// A fence the transcript keeps: a message that opens on `<` is read as Claude Code's own.
pub const FENCE_OPEN: &str = "````shell";
pub const FENCE_CLOSE: &str = "\n````";

/// `text` with each command before it in a fence, its line then its output whole.
pub fn fenced(runs: &[ShellRun], text: &str) -> String {
    let mut out = String::new();
    for run in runs {
        let exit = run
            .exit
            .map_or_else(String::new, |one| format!(" exit={one}"));
        let (line, lines) = (&run.line, run.lines);
        let output = run.output.trim_end_matches('\n');
        let output = match output.is_empty() {
            true => String::new(),
            false => format!("\n{output}"),
        };
        out.push_str(&format!(
            "{FENCE_OPEN}{exit} lines={lines}\n$ {line}{output}{FENCE_CLOSE}\n\n"
        ));
    }
    out.push_str(text);
    out
}
