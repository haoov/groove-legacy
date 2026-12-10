//! The full-screen programs Groove's bash refuses: they need a terminal the prompt is not.

/// Programs that take over the whole screen.
const FULL_SCREEN: &[&str] = &[
    "vi",
    "vim",
    "nvim",
    "view",
    "nano",
    "emacs",
    "pico",
    "micro",
    "hx",
    "less",
    "more",
    "most",
    "man",
    "top",
    "htop",
    "btop",
    "k9s",
    "tmux",
    "screen",
    "watch",
    "mc",
    "ranger",
    "lazygit",
    "tig",
    "fzf",
    "nmtui",
    "alsamixer",
    "ncdu",
    "iotop",
    "nethogs",
];

/// The first full-screen program `line` runs, by the first word of each of its commands.
pub fn full_screen(line: &str) -> Option<&str> {
    let commands = line.split(['|', ';', '&', '(', ')', '`', '\n']);
    let mut firsts = commands.filter_map(|one| first(one.split_whitespace()));
    firsts.find(|word| {
        let name = word.rsplit('/').next().unwrap_or(word);
        FULL_SCREEN.contains(&name)
    })
}

/// The program a command runs: its first word past `VAR=value`, `sudo`, `env`, `exec` and `time`.
fn first<'a>(mut words: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    words.find(|word| {
        let prefix = matches!(
            *word,
            "sudo" | "env" | "exec" | "time" | "nohup" | "command"
        );
        !prefix && !word.contains('=') && !word.starts_with('-')
    })
}
