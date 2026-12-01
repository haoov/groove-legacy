//! CLUSTER's two columns, the contexts then the namespaces of the one held, and KINDS' list:
//! read from what the Kubernetes tab already holds.

use groove_controllers::{AppState, Command, cluster};

use super::{Finder, Hit, Line, Outcome, Picked, Source};
use crate::hit::Picks;
use crate::views::session::resources::{
    How, ResourcesUi, ScopeLine, Scoping, WHOLE_NAME, contexts, scope_lines, shows,
};
use groove_ui_kit::base::style::Role;

fn scoping(which: Picks, query: &str) -> Scoping {
    let mut scoping = Scoping::new(which);
    scoping.query.set(query);
    scoping
}

/// Every context Settings knows, in its order, held or not; then any held that it no longer knows.
pub fn context_lines(app: &AppState, query: &str) -> Vec<ScopeLine> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let held = contexts(open);
    let known: Vec<&str> = app
        .config
        .clusters()
        .iter()
        .map(|one| one.context.as_str())
        .collect();
    let gone = held.iter().filter(|one| !known.contains(one)).copied();
    let all = known.iter().copied().chain(gone);
    let line = |context: &str| match held.contains(&context) {
        true => ScopeLine::Held(context.to_string()),
        false => ScopeLine::Known(context.to_string()),
    };
    let hit = |one: &&str| query.is_empty() || groove_types::fuzzy(one, query);
    all.filter(hit).map(line).collect()
}

/// The namespaces of `context`, its whole cluster first, the ones picked lately before the rest
/// while nothing is typed; none while it is not held.
pub fn namespace_lines(
    app: &AppState,
    context: &str,
    query: &str,
    recent: &[String],
) -> Vec<ScopeLine> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let all = scope_lines(app, open, &scoping(Picks::Namespaces, query));
    let of =
        |line: &ScopeLine| matches!(line, ScopeLine::Namespace(pair) if pair.context == context);
    let mine: Vec<ScopeLine> = all.into_iter().filter(of).collect();
    let lately = |line: &ScopeLine| query.is_empty() && recent.contains(&line.label());
    let (picked, rest): (Vec<ScopeLine>, Vec<ScopeLine>) = mine.into_iter().partition(lately);
    if picked.is_empty() {
        return rest;
    }
    let head = |word: &str| ScopeLine::Heading(word.to_string());
    let mut out = vec![head("recent")];
    out.extend(picked);
    out.push(head("all"));
    out.extend(rest);
    out
}

/// The lines as the finder draws them, a context in its hue.
pub fn drawn(app: &AppState, lines: &[ScopeLine]) -> Vec<Line> {
    let hit = |label: &str, hue: Option<&str>| Hit {
        key: label.to_string(),
        label: label.to_string(),
        status: None,
        note: String::new(),
        line: None,
        session: None,
        hue: hue
            .and_then(|context| app.config.cluster(context))
            .map(|one| Role::Hue(one.hue)),
    };
    let one = |line: &ScopeLine| match line {
        ScopeLine::Heading(head) => Line::Head(head.clone()),
        ScopeLine::Held(context) | ScopeLine::Known(context) => {
            Line::Hit(hit(context, Some(context)))
        }
        ScopeLine::Namespace(pair) => {
            Line::Hit(hit(pair.namespace.as_deref().unwrap_or(WHOLE_NAME), None))
        }
    };
    lines.iter().map(one).collect()
}

/// What stands ticked: the contexts held, or the namespaces the list shows.
pub fn ticked(app: &AppState, held: &ResourcesUi, lines: &[ScopeLine]) -> Vec<String> {
    let open = app.session.selected();
    let on = |line: &&ScopeLine| match line {
        ScopeLine::Held(_) => true,
        ScopeLine::Namespace(pair) => open.is_some_and(|open| shows(open, held, pair)),
        _ => false,
    };
    let label = |line: &ScopeLine| match line {
        ScopeLine::Namespace(pair) => pair.namespace.clone().unwrap_or(WHOLE_NAME.to_string()),
        other => other.label(),
    };
    lines.iter().filter(on).map(label).collect()
}

/// The lines that act, headings left out.
pub fn acting(lines: Vec<ScopeLine>) -> Vec<ScopeLine> {
    lines
        .into_iter()
        .filter(|one| !matches!(one, ScopeLine::Heading(_)))
        .collect()
}

/// Every kind the session's contexts serve, its short names and group in its label.
pub fn kinds(app: &AppState) -> Vec<Hit> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let choices = crate::palette::kind_choices(app, open).into_iter();
    choices
        .map(|(label, value)| Hit {
            key: value,
            label,
            status: None,
            note: String::new(),
            line: None,
            session: None,
            hue: None,
        })
        .collect()
}

impl Finder {
    /// The context the namespaces column stands on: the one crossed from, else the one shown
    /// under the cursor.
    pub fn context(&self, app: &AppState) -> Option<String> {
        if self.side {
            return self.held.clone();
        }
        match acting(context_lines(app, self.query.text()))
            .into_iter()
            .nth(self.selected)?
        {
            ScopeLine::Held(context) => Some(context),
            _ => None,
        }
    }

    /// Where the context crossed from stands in the whole list of contexts.
    pub fn held_at(&self, app: &AppState) -> usize {
        let all = acting(context_lines(app, ""));
        let named = |one: &ScopeLine| Some(one.label()) == self.held;
        all.iter().position(named).unwrap_or(0)
    }

    /// The context under the cursor, shown or not.
    fn under(&self, app: &AppState) -> Option<String> {
        match acting(context_lines(app, self.query.text()))
            .into_iter()
            .nth(self.selected)?
        {
            ScopeLine::Held(context) | ScopeLine::Known(context) => Some(context),
            _ => None,
        }
    }

    /// The line the cursor stands on in the column it is in.
    pub fn scope_line(&self, app: &AppState) -> Option<ScopeLine> {
        let lines = match self.side {
            false => context_lines(app, self.query.text()),
            true => namespace_lines(
                app,
                &self.context(app)?,
                self.query.text(),
                self.recent_of(Source::Cluster),
            ),
        };
        acting(lines).into_iter().nth(self.selected)
    }

    /// An arrow crossing: to the namespaces of a context shown only.
    pub(super) fn arrowed(&mut self, app: &AppState, right: bool) {
        if right && self.context(app).is_none() {
            return;
        }
        self.sided(app, right);
    }

    /// The cursor taken to the namespaces of the context under it, its filter cleared; or back
    /// to that context in the whole list.
    pub(crate) fn sided(&mut self, app: &AppState, namespaces: bool) {
        match (self.side, namespaces) {
            (false, true) => {
                let Some(context) = self.under(app) else {
                    return;
                };
                (self.held, self.selected, self.side) = (Some(context), 0, true);
            }
            (true, false) => {
                self.selected = self.held_at(app);
                (self.held, self.side) = (None, false);
            }
            _ => return,
        }
        self.query = Default::default();
    }

    /// A line chosen: alone on ENTER, which closes the box; shown or hidden on SPACE.
    pub(super) fn scoped(&self, app: &AppState, how: How) -> Option<Picked> {
        let line = self.scope_line(app)?;
        Some(Picked::Scope(line, how))
    }

    /// What CLUSTER and KINDS read on opening: each whole cluster's namespaces, the kinds unknown.
    pub(super) fn kube_asked(&self, app: &AppState) -> Vec<Command> {
        let Some(open) = app.session.selected() else {
            return Vec::new();
        };
        let store = &app.cluster.store;
        let held = contexts(open).into_iter();
        match self.source {
            Source::Cluster => held
                .map(|context| cluster::Command::ListNamespaces {
                    context: context.to_string(),
                })
                .map(Command::Cluster)
                .collect(),
            Source::Kinds => held
                .filter(|one| store.kinds(one).is_none() && !store.discovering(one))
                .map(|context| cluster::Command::Discover {
                    context: context.to_string(),
                    again: false,
                })
                .map(Command::Cluster)
                .collect(),
            _ => Vec::new(),
        }
    }

    /// SPACE: a context attached or let go of; a namespace shown or not, the box kept open.
    pub(super) fn spaced(&self, app: &AppState) -> Outcome {
        let how = match self.scope_line(app) {
            Some(ScopeLine::Held(_)) => How::Detach,
            _ => How::Toggle,
        };
        self.chosen(app, how)
    }

    /// ENTER: on a context, its namespaces, the context shown first when it is not; on a
    /// namespace, that namespace alone.
    pub(super) fn entered(&mut self, app: &AppState) -> Outcome {
        let outcome = match self.scope_line(app) {
            Some(ScopeLine::Held(_)) => Outcome::default(),
            Some(ScopeLine::Known(_)) => self.chosen(app, How::Toggle),
            _ => return self.chosen(app, How::Alone),
        };
        self.sided(app, true);
        outcome
    }

    pub(super) fn chosen(&self, app: &AppState, how: How) -> Outcome {
        Outcome {
            close: how == How::Alone,
            picked: self.scoped(app, how),
            ..Outcome::default()
        }
    }

    pub(super) fn cluster_hits(&self, app: &AppState) -> Vec<Hit> {
        let lines = match self.side {
            false => context_lines(app, self.query.text()),
            true => self.context(app).map_or_else(Vec::new, |context| {
                namespace_lines(
                    app,
                    &context,
                    self.query.text(),
                    self.recent_of(Source::Cluster),
                )
            }),
        };
        let drawn = drawn(app, &acting(lines));
        drawn
            .into_iter()
            .filter_map(|one| match one {
                Line::Hit(hit) => Some(hit),
                Line::Head(_) => None,
            })
            .collect()
    }
}
