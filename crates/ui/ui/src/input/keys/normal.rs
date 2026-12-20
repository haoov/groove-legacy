//! NORMAL: a bare key commands the region that has the keys, and never types.

use groove_controllers::{AppState, Command};
use groove_gfx::Rect;
use groove_types::{Caret, Edit, Motion};

use super::super::{Delta, Key, Modifiers};
use crate::editor::Editing;
use crate::hit::{Hits, Target};
use crate::keymap::{Keymap, Normal, normal, prefixes, shifted};
use crate::layout::Layout;
use crate::views::session::TerminalPane;
use crate::views::session::agent_pane::Band;
use crate::views::session::resources::{ListPane, ObjectPane};
use crate::{KeyMode, Region, Ui};
use groove_ui_kit::base::ctx::Metrics;

/// What a key does in NORMAL; `None` hands it to the region's own handler.
pub(super) fn keyed(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, seen): (&Keymap, (&Hits, Metrics)),
) -> Option<Vec<Command>> {
    if mods.alt || ui.key_mode(app) != KeyMode::Normal {
        return None;
    }
    let region = ui.region(app);
    let plain = !mods.ctrl && !mods.shift;
    if region == Region::Chat
        && plain
        && let Some(done) = super::carded::walked(key, ui, app, seen.0)
    {
        return Some(done);
    }
    if region == Region::Chat && crate::input::answer::keyed(app, ui, key).is_some() {
        return None;
    }
    let act = match act_of(region, (key, mods), ui, seen.1.tick) {
        Ok(act) => act,
        Err(done) => return done,
    };
    let done = heard(act, region, ui, app, (keymap, seen));
    ui.count = None;
    Some(done)
}

/// What NORMAL's act does in `region`.
fn heard(
    act: Normal,
    region: Region,
    ui: &mut Ui,
    app: &AppState,
    (keymap, seen): (&Keymap, (&Hits, Metrics)),
) -> Vec<Command> {
    if matches!(region, Region::Code | Region::Reading)
        && let Some(done) = super::bar::slashed(act, ui, app, seen)
    {
        return done;
    }
    if region == Region::Code
        && let Some(done) = super::stream::acted(act, ui, app, seen)
    {
        return done;
    }
    if region == Region::Code
        && let Some(done) = super::edited::acted(act, ui, app)
    {
        return done;
    }
    if region == Region::Code
        && let Some(done) = super::code::acted(act, ui, app, seen)
    {
        return done;
    }
    if let Some(key) = arrowed(act).filter(|_| moves_by_keys(act, region)) {
        let sideways = matches!(act, Normal::Left | Normal::Right);
        let times = if sideways { ui.count.unwrap_or(1) } else { 1 };
        let mut sent = Vec::new();
        for _ in 0..times {
            let key = (key, Modifiers::default());
            sent.extend(super::in_pane(key, ui, app, keymap, seen));
        }
        return sent;
    }
    acted(act, region, ui, app, seen)
}

/// A key of the leader in any NORMAL, a line's too, before the line or the pane takes it.
pub(super) fn led(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let normal = ui.key_mode(app) == KeyMode::Normal && !mods.alt && !mods.ctrl;
    let started = ui.prefix.is_empty() && key == Key::Char(' ');
    if !normal || !(started || ui.prefix.starts_with(' ')) {
        return None;
    }
    let region = ui.region(app);
    match act_of(region, (key, mods), ui, seen.1.tick) {
        Ok(act) => Some(acted(act, region, ui, app, seen)),
        Err(done) => Some(done.unwrap_or_default()),
    }
}

/// What `key` stands for after the prefix waiting; else what the key does instead.
fn act_of(
    region: Region,
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    tick: u64,
) -> Result<Normal, Option<Vec<Command>>> {
    let pending = std::mem::take(&mut ui.prefix);
    if let (Some(seek), Key::Char(letter)) = (super::counts::seeking(region, &pending), key) {
        return Ok(Normal::Sought(seek, letter));
    }
    if pending.is_empty() && !mods.ctrl && super::counts::counted(ui, key) {
        return Err(Some(Vec::new()));
    }
    if let (Key::Char(next), false) = (key, mods.ctrl) {
        let typed = format!("{pending}{next}");
        if prefixes(region, &typed) {
            if pending.is_empty() {
                ui.prefixed = tick;
            }
            ui.prefix = typed;
            return Err(Some(Vec::new()));
        }
    }
    let act = normal(region, (&pending, key), mods.ctrl).filter(|one| *one != Normal::Own);
    let act = act.map(|one| if mods.shift { shifted(one) } else { one });
    if let (Some(Normal::Seeking(_)), Key::Char(first)) = (act, key) {
        (ui.prefix, ui.prefixed) = (first.to_string(), tick);
        return Err(Some(Vec::new()));
    }
    act.ok_or_else(|| {
        let held = !pending.is_empty() || region.holds_back(key);
        (!mods.ctrl && held).then(Vec::new)
    })
}

/// Whether the region's own handler takes the move as an arrow.
fn moves_by_keys(act: Normal, region: Region) -> bool {
    match region {
        Region::Chat
        | Region::Forge
        | Region::Overview
        | Region::Table
        | Region::Object
        | Region::Reading
        | Region::Rail
        | Region::Sidebar
        | Region::Terminal => false,
        Region::Code => !matches!(
            act,
            Normal::Top | Normal::Bottom | Normal::HalfDown | Normal::HalfUp
        ),
    }
}

fn acted(
    act: Normal,
    region: Region,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    let tokens = seen.1.tokens();
    let page = room(ui, app, region, seen).h / 2.0;
    if let Some(commands) = own(act, region, ui, app, seen) {
        return commands;
    }
    match (act, region) {
        (Normal::Run(action), _) => return super::app::run(action, ui, app),
        (Normal::Find(source), _) => return super::found::opened(ui, app, source),
        (Normal::Delete, _) => {
            let open = app.session.selected();
            return open.map(crate::palette::away).into_iter().collect();
        }
        (Normal::Resize, _) => ui.resizing = true,
        (Normal::Command, _) => return super::prompt::opened(ui, app, Band::Command),
        (Normal::Insert, Region::Chat | Region::Forge | Region::Overview | Region::Reading) => {
            return super::prompt::opened(ui, app, Band::Agent);
        }
        (Normal::Insert, _) => ui.switch_mode(app, KeyMode::Insert),
        (Normal::Append(spot), Region::Code) => return super::edited::appended(spot, ui, app),
        (Normal::Line, _) => return super::prompt::opened(ui, app, Band::Agent),
        (Normal::Top | Normal::Bottom, Region::Code) => {
            return ended(app, ui, act == Normal::Bottom).into_iter().collect();
        }
        (Normal::HalfDown | Normal::HalfUp, Region::Code) => {
            let half = super::panes::halved(page * 2.0, tokens.line);
            let down = act == Normal::HalfDown;
            return super::panes::paged(app, ui, down, half)
                .into_iter()
                .collect();
        }
        (Normal::HalfDown, _) => return scrolled(-page, region, ui, app, seen),
        (Normal::HalfUp, _) => return scrolled(page, region, ui, app, seen),
        (Normal::Down, Region::Reading) => return scrolled(-tokens.line, region, ui, app, seen),
        (Normal::Up, Region::Reading) => return scrolled(tokens.line, region, ui, app, seen),
        (Normal::Top, Region::Reading) => return scrolled(FAR, region, ui, app, seen),
        (Normal::Bottom, Region::Reading) => return scrolled(-FAR, region, ui, app, seen),
        _ => {}
    }
    Vec::new()
}

/// What the region's own rows do with the key.
fn own(
    act: Normal,
    region: Region,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    match region {
        Region::Chat => super::chat::acted(act, ui, app, seen),
        Region::Forge => super::forge::acted(act, ui, app, seen),
        Region::Overview => super::overview::acted(act, ui, app, seen),
        Region::Table => super::grid::keyed::<ListPane>(act, ui, app, seen),
        Region::Object => super::grid::keyed::<ObjectPane>(act, ui, app, seen),
        Region::Terminal => super::grid::keyed::<TerminalPane>(act, ui, app, seen),
        Region::Rail => super::rail::acted(act, ui, app, seen),
        Region::Sidebar => super::listed::acted(act, ui, app, seen),
        _ => None,
    }
}

/// Farther than any column scrolls.
const FAR: f32 = 1.0e9;

/// The arrow or the end a move stands for, as the region's own handler reads it.
fn arrowed(act: Normal) -> Option<Key> {
    match act {
        Normal::Down => Some(Key::Down),
        Normal::Up => Some(Key::Up),
        Normal::Left => Some(Key::Left),
        Normal::Right => Some(Key::Right),
        Normal::LineStart | Normal::Top => Some(Key::Home),
        Normal::LineEnd | Normal::Bottom => Some(Key::End),
        Normal::HalfDown => Some(Key::PageDown),
        Normal::HalfUp => Some(Key::PageUp),
        _ => None,
    }
}

/// The caret on the buffer's first or last line.
fn ended(app: &AppState, ui: &Ui, last: bool) -> Option<Command> {
    let line = if last { usize::MAX } else { 0 };
    let editing = Editing::keyed(app, ui)?;
    Some(editing.edit(Edit::Move(Motion::To(Caret::new(line, 0)))))
}

/// The region turned as a wheel turns it, `down` pixels up the page.
fn scrolled(
    down: f32,
    region: Region,
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Vec<Command> {
    let rect = room(ui, app, region, (hits, metrics));
    let point = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let delta = Delta::Pixels { across: 0.0, down };
    super::super::scroll::scroll(point, delta, ui, app, hits, metrics)
}

/// Where the region stands: the half with the keys when the middle is split.
fn room(ui: &Ui, app: &AppState, region: Region, (hits, metrics): (&Hits, Metrics)) -> Rect {
    let layout = Layout::of(metrics, ui);
    match region {
        Region::Rail => layout.sessions,
        Region::Sidebar => layout.sidebar,
        Region::Terminal => shell(app)
            .and_then(|one| hits.rect_of(&one))
            .unwrap_or(layout.manual),
        _ => hits
            .rect_of(&Target::Half(ui.session.view))
            .unwrap_or(layout.agent),
    }
}

/// The terminal's grid.
fn shell(app: &AppState) -> Option<Target> {
    let session = app.session.selected.as_ref()?;
    Some(Target::Shell(app.shell.held(session)?))
}
