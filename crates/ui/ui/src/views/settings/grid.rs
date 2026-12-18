//! Settings as a pane of the grid: the sections pinned, then a block a group of rows.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;

use super::rows::{self, Section};
use super::{SettingsUi, clusters};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, Target, chat::Laid};
use crate::views::grid::rule::cut_end;
use crate::views::grid::{Blocks, Choice, Field, Grid, Ground, Pane, Place, Row, Span, key_of};

pub(crate) struct SettingsPane;

/// The pinned block's key.
const HEAD: u64 = 0x4845_4144;
/// The cell a row's label starts at.
pub(super) const INSET: usize = 2;
/// The most cells the labels take.
const LABELS: usize = 28;

/// The rows laid for one state of what they read: the sections, then each block's key and rows.
#[derive(Debug, Default)]
pub(crate) struct Built {
    head: Row<'static>,
    blocks: Vec<(u64, Vec<Row<'static>>)>,
    found: usize,
}

/// The rows built, and the revision they were built at.
pub(crate) struct Shown {
    built: Rc<Built>,
    revision: u64,
}

impl Shown {
    /// How many settings the search found.
    pub(crate) fn found(&self) -> usize {
        self.built.found
    }
}

impl Blocks for Shown {
    fn count(&self) -> usize {
        1 + self.built.blocks.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        match at.checked_sub(1) {
            None => vec![self.built.head.clone()],
            Some(at) => self.built.blocks[at].1.clone(),
        }
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(
            at.checked_sub(1)
                .map_or(1, |at| self.built.blocks[at].1.len()),
        )
    }

    fn key(&self, at: usize) -> u64 {
        at.checked_sub(1).map_or(HEAD, |at| self.built.blocks[at].0)
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// The stamps of what the rows read.
fn revision(app: &AppState, settings: &SettingsUi) -> u64 {
    let read = (app.config.stamp(), app.skill.stamp(), app.cluster.stamp());
    key_of((read, settings.form.stamp()))
}

fn built(app: &AppState, settings: &SettingsUi, cols: usize) -> Built {
    let form = &settings.form;
    let head = sections(app, form.section);
    let query = form.search.text();
    if query.is_empty() && form.section == Section::Clusters {
        let blocks = clusters::blocks(app, cols);
        return Built {
            head,
            blocks,
            found: 0,
        };
    }
    let shown: Vec<rows::Row> = rows::rows(app, settings)
        .into_iter()
        .filter(|row| match query.is_empty() {
            true => row.section == form.section,
            false => row.matches(query),
        })
        .collect();
    let label = shown
        .iter()
        .map(|one| crate::views::grid::width(&one.label));
    let label = INSET + label.max().unwrap_or_default().min(LABELS) + 2;
    let mut blocks: Vec<(u64, Vec<Row<'static>>)> = Vec::new();
    let mut under = None;
    for one in &shown {
        let group = (one.section, one.group);
        if under != Some(group) {
            under = Some(group);
            blocks.push((
                key_of((one.section.label(), one.group)),
                heading(one, query),
            ));
        }
        if let Some((_, rows)) = blocks.last_mut() {
            rows.push(setting(one, label));
        }
    }
    for (_, rows) in &mut blocks {
        rows.push(Row::blank());
    }
    Built {
        head,
        blocks,
        found: shown.len(),
    }
}

/// `SETUP 2  PROVIDERS  CLUSTERS …`: one choice a section, `h` and `l` between them.
fn sections(app: &AppState, up: Section) -> Row<'static> {
    let choice = |one: &Section| {
        let needs = needs(app, *one);
        let label = match needs {
            0 => one.label().to_uppercase(),
            n => format!("{} {n}", one.label().to_uppercase()),
        };
        let choice = Choice::new(label, *one == up, Target::SettingsSection(*one));
        match needs {
            0 => choice,
            _ => choice.role(Role::Attention),
        }
    };
    Field::Choice(Section::ALL.iter().map(choice).collect()).row()
}

/// How many things a section still needs.
fn needs(app: &AppState, section: Section) -> usize {
    match section {
        Section::Setup => rows::setup_left(app),
        Section::Providers => usize::from(rows::no_source(app)) + rows::source_gaps(app),
        _ => 0,
    }
}

/// A group's name over its rows, its section's before it while a search mixes them.
pub(super) fn heading(one: &rows::Row, query: &str) -> Vec<Row<'static>> {
    let name = match (query.is_empty(), one.group.is_empty()) {
        (true, true) => return Vec::new(),
        (true, false) => one.group.to_string(),
        (false, true) => one.section.label().to_string(),
        (false, false) => format!("{} · {}", one.section.label(), one.group),
    };
    vec![named(name)]
}

/// `NAME` in the faint role, as a group's head.
pub(super) fn named(name: String) -> Row<'static> {
    Row::of(vec![Span::named(name.to_uppercase(), Role::Faint)])
}

/// One setting: its label, then its fields; a field being typed on its well.
fn setting(one: &rows::Row, label: usize) -> Row<'static> {
    let mut row = Row::blank();
    row.to(INSET);
    let room = label.saturating_sub(INSET + 2);
    row.push(Span::thin(cut_end(&one.label, room), Role::Muted));
    row.to(label);
    for (at, field) in one.value.iter().cloned().enumerate() {
        if at > 0 {
            row.push(Span::gap(2));
        }
        row.sides = row.sides.take().or_else(|| field.sides());
        row.enter = row.enter.take().or_else(|| field.entered());
        if let Some(caret) = field.caret() {
            (row.ground, row.inset) = (Ground::Well, row.width());
            row.caret = Some(row.width() + caret);
        }
        row.spans.extend(field.spans());
    }
    row
}

impl Pane for SettingsPane {
    type Blocks<'a> = Shown;
    const SCROLLER: Scroller = Scroller::Settings;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Shown>> {
        let settings = &ui.settings;
        let revision = revision(app, settings);
        let built = settings
            .built
            .of((revision, cols), || built(app, settings, cols));
        let shown = Shown { built, revision };
        Some(Grid::kept(shown, &settings.counted, cols).pinning(1))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.settings.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.settings.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.settings()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.settings_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }
}
