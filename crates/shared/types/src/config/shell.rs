//! How Groove starts its own bash.

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShellConfig {
    /// Source `~/.bashrc` before `~/.config/groove/shell.bash`.
    #[serde(default = "on")]
    pub bashrc: bool,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self { bashrc: true }
    }
}

impl ShellConfig {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn on() -> bool {
    true
}
