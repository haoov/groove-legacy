//! The marks a shell writes among its bytes: OSC 133 around each command, OSC 7 for its folder,
//! OSC 633 for its `KUBECONFIG` and for a command whose output goes to the agent.

/// One mark: the prompt drawn, the line typed, its output begun, its end, the folder now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Mark {
    Prompt,
    Input,
    Output,
    Done(Option<i32>),
    Cwd(String),
    /// The shell's `KUBECONFIG`, empty when it is unset.
    Kubeconfig(String),
    /// The folder's git branch, empty outside a repository.
    Branch(String),
    /// The next command's output goes to the agent.
    Send,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum State {
    #[default]
    Text,
    Esc,
    Osc,
    OscEsc,
}

/// The longest OSC payload kept; a longer one is no mark.
const MOST: usize = 4096;

/// Finds marks across chunks: a sequence cut between two reads is still found.
#[derive(Debug, Default)]
pub(crate) struct Scanner {
    state: State,
    held: Vec<u8>,
}

impl Scanner {
    /// Each mark in `bytes`, with the index just past the sequence that carried it.
    pub fn scan(&mut self, bytes: &[u8]) -> Vec<(usize, Mark)> {
        let mut found = Vec::new();
        for (at, &byte) in bytes.iter().enumerate() {
            self.state = match (self.state, byte) {
                (State::Text | State::Esc, 0x1b) => State::Esc,
                (State::Esc | State::OscEsc, b']') => {
                    self.held.clear();
                    State::Osc
                }
                (State::Osc, 0x07) | (State::OscEsc, b'\\') => {
                    found.extend(parse(&self.held).map(|mark| (at + 1, mark)));
                    State::Text
                }
                (State::Osc, 0x1b) => State::OscEsc,
                (State::Osc, _) => {
                    if self.held.len() < MOST {
                        self.held.push(byte);
                    }
                    State::Osc
                }
                _ => State::Text,
            };
        }
        found
    }
}

fn parse(osc: &[u8]) -> Option<Mark> {
    let text = std::str::from_utf8(osc).ok()?;
    if let Some(rest) = text.strip_prefix("133;") {
        let mut parts = rest.split(';');
        return match parts.next()? {
            "A" => Some(Mark::Prompt),
            "B" => Some(Mark::Input),
            "C" => Some(Mark::Output),
            "D" => Some(Mark::Done(parts.next().and_then(|one| one.parse().ok()))),
            _ => None,
        };
    }
    if text == "633;GrooveSend" {
        return Some(Mark::Send);
    }
    if let Some(value) = text.strip_prefix("633;P;Kubeconfig=") {
        return Some(Mark::Kubeconfig(value.to_string()));
    }
    if let Some(value) = text.strip_prefix("633;P;Branch=") {
        return Some(Mark::Branch(value.to_string()));
    }
    let url = text.strip_prefix("7;")?.strip_prefix("file://")?;
    let path = &url[url.find('/')?..];
    Some(Mark::Cwd(decoded(path)))
}

/// `%XX` escapes turned back into their bytes.
fn decoded(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|two| u8::from_str_radix(std::str::from_utf8(two).ok()?, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
