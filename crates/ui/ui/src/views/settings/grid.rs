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
use crate::views::grid::{
    Choice, Field, Grid, Ground, Itemed, Pane, Place, Row, Sheet, Span, key_of, whole,
};

pub(crate) struct SettingsPane;

/// The pinned block's key, then the items of a group besides its settings: its name, its blank.
const HEAD: u64 = 0x4845_4144;
const GROUP: u64 = 0x4752_4f55;
const END: u64 = 0x454e_4400;
/// The cell a row's label starts at.
pub(super) const INSET: usize = 2;
/// The most cells the labels take.
const LABELS: usize = 28;

/// The rows laid for one state of what they read: the sections, then a block a group.
#[derive(Debug, Default)]
pub(crate) struct Built {
    blocks: Rc<Vec<(u64, Itemed<'static>)>>,
    found: usize,
}

impl Built {
    /// How many settings the search found.
    pub(crate) fn found(&self) -> usize {
        self.found
    }
}

/// The stamps of what the rows read.
fn revision(app: &AppState, settings: &SettingsUi) -> u64 {
    let read = (app.config.stamp(), app.skill.stamp(), app.cluster.stamp());
    key_of((read, settings.form.stamp()))
}

fn built(app: &AppState, settings: &SettingsUi, cols: usize) -> Built {
    let form = &settings.form;
    let mut blocks = vec![(HEAD, whole(vec![sections(app, form.section)]))];
    let query = form.search.text();
    if query.is_empty() && form.section == Section::Clusters {
        blocks.extend(clusters::blocks(app, cols));
        return Built {
            blocks: Rc::new(blocks),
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
    let mut under = None;
    for one in &shown {
        let group = (one.section, one.group);
        if under != Some(group) {
            under = Some(group);
            let key = key_of((one.section.label(), one.group));
            blocks.push((key, vec![(GROUP, heading(one, query))]));
        }
        if let Some((_, items)) = blocks.last_mut() {
            let mut id = key_of(&one.label);
            while items.iter().any(|(taken, _)| *taken == id) {
                id = key_of(id);
            }
            items.push((id, vec![setting(one, label)]));
        }
    }
    for (_, items) in blocks.iter_mut().skip(1) {
        items.push((END, vec![Row::blank()]));
    }
    Built {
        blocks: Rc::new(blocks),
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
    type Blocks<'a> = Sheet;
    const SCROLLER: Scroller = Scroller::Settings;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Sheet>> {
        let settings = &ui.settings;
        let revision = revision(app, settings);
        let built = settings
            .built
            .of((revision, cols), || built(app, settings, cols));
        let sheet = Sheet {
            blocks: built.blocks.clone(),
            revision,
        };
        Some(Grid::kept(sheet, &settings.counted, cols).pinning(1))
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
