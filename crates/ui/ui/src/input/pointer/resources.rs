//! What a click in the Kubernetes mode does: a kind is listed, an object opened.

use groove_controllers::{AppState, Command, cluster, session, workspace};

use crate::columns::{Columns, hold};
use crate::hit::{Hits, Target};
use crate::views::session::View;
use crate::views::session::resources::{self, Opens, ResourcesUi};
use crate::{Corner, Menu, Of};
use crate::{Overlay, Ui};

pub(super) fn acted(
    target: &Target,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
) -> Option<Vec<Command>> {
    logs(target, ui, hits)
        .or_else(|| viewed(target, ui))
        .or_else(|| pinned(target, ui, app))
        .or_else(|| drafted(target, ui, app))
        .or_else(|| argo(target, ui, app))
        .or_else(|| listed(target, ui, app))
}

/// The band's pin toggled, a pinned list shown, or let go by its cross.
fn pinned(target: &Target, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    let open = app.session.selected()?;
    let held = &mut ui.session.resources;
    match target {
        Target::ResourcePin => Some(resources::pins::toggled(app, held)),
        Target::PinnedList(pin) => {
            resources::pins::restore(held, app, open, pin);
            Some(Vec::new())
        }
        Target::Unpin(pin) => {
            let session = open.session.id.clone();
            let pin = (**pin).clone();
            Some(vec![Command::Session(session::Command::Unpin {
                session,
                pin,
            })])
        }
        _ => None,
    }
}

/// A click on the YAML's bar: EDIT, APPLY or DISCARD.
fn drafted(target: &Target, ui: &Ui, app: &AppState) -> Option<Vec<Command>> {
    let key = Box::new(ui.session.resources.tab()?.link.key());
    let asked = match target {
        Target::YamlWrite(on) => {
            let (session, on) = (app.session.selected.clone()?, *on);
            cluster::Command::WriteYaml { session, key, on }
        }
        Target::YamlApply => {
            let session = app.session.selected.clone()?;
            cluster::Command::ApplyYaml { session, key }
        }
        _ => return None,
    };
    Some(vec![Command::Cluster(asked)])
}

/// The Application tab's SYNC, asked over its diff, and its REFRESH, run at once.
fn argo(target: &Target, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    let tab = ui.session.resources.tab_mut()?;
    let write = match target {
        Target::ArgoSync => resources::Write::Sync { prune: false },
        Target::ArgoRefresh => resources::Write::Refresh { hard: false },
        _ => return None,
    };
    let written = resources::Written {
        session: app.session.selected.clone()?,
        uid: String::new(),
        link: tab.link.clone(),
        write,
        resources: Vec::new(),
    };
    if write.immediate() {
        return Some(vec![written.command()]);
    }
    tab.show(resources::ObjectView::Diff);
    ui.ask(crate::Asking::Row(Box::new(written)));
    Some(Vec::new())
}

/// The sync of a list row's Application, asked in the popup.
fn synced(ui: &mut Ui, app: &AppState, uid: &str) -> Option<()> {
    let open = app.session.selected()?;
    let link = resources::row_link(app, open, &ui.session.resources, uid)?;
    let written = resources::Written {
        session: open.session.id.clone(),
        uid: uid.to_string(),
        link,
        write: resources::Write::Sync { prune: false },
        resources: Vec::new(),
    };
    ui.ask(crate::Asking::Row(Box::new(written)));
    Some(())
}

/// The sync of an Application's resource alone, by its drift path, asked in the popup.
fn alone(ui: &mut Ui, app: &AppState, path: &str) -> Option<()> {
    let session = app.session.selected()?.session.id.clone();
    let target = Target::ResourceDrift(path.to_string(), None);
    let written = super::synced::one(ui, app, &session, &target).pop()?;
    ui.ask(crate::Asking::Row(Box::new(written)));
    Some(())
}

/// A click on the sidebar, the list, or an object's tab.
fn listed(target: &Target, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    let held = &mut ui.session.resources;
    match target {
        Target::ResourceKind(kind) => {
            (held.kind, held.place.scroll, held.showing) = (Some(kind.clone()), 0.0, None);
        }
        Target::ResourceSearch => held.typing = true,
        Target::ResourceGroup(group) => {
            groove_types::toggle(&mut held.folded, group.clone());
        }
        Target::ResourceSort(label) => {
            let sort = match held.tab_mut() {
                Some(tab) => &mut *tab.sort,
                None => &mut held.sort,
            };
            *sort = groove_ui_kit::widgets::sort_clicked(sort.take(), label.clone());
        }
        Target::ResourceFollow(opens) => return Some(followed(ui, (**opens).clone())),
        Target::ResourceCopy(text, _) => {
            let copy = groove_controllers::cluster::Command::CopyValue { text: text.clone() };
            return Some(vec![Command::Cluster(copy)]);
        }
        Target::ResourceDrift(path, _) => {
            let tab = held.tab_mut()?;
            tab.show(resources::ObjectView::Diff);
            tab.argo.landing = Some(path.clone());
        }
        Target::ResourceRow(uid) => {
            let open = app.session.selected()?;
            let link = resources::row_link(app, open, &ui.session.resources, uid)?;
            ui.session.resources.open(link);
        }
        Target::ResourceSync(uid) => synced(ui, app, uid)?,
        Target::ResourceSyncOne(path) => alone(ui, app, path)?,
        Target::ResourceShow(uid, view) => {
            let open = app.session.selected()?;
            let link = resources::row_link(app, open, &ui.session.resources, uid)?;
            ui.session.resources.open(link);
            ui.session.resources.tab_mut()?.show(*view);
        }
        _ if tabbed(target, held) => {}
        _ => return None,
    }
    Some(Vec::new())
}

/// A ctrl+click on a link, not a copy: its object's tab, its repo in the session, or its commit's diff.
pub(super) fn followed(ui: &mut Ui, opens: Opens) -> Vec<Command> {
    let shown = |repo, target, sha| {
        let target = Some(target);
        let show = workspace::Command::ShowRepo { repo, target, sha };
        vec![Command::Workspace(show)]
    };
    match opens {
        Opens::Object(link) => {
            ui.session.resources.open(link);
            Vec::new()
        }
        Opens::Repo { repo, target } => {
            ui.session.going = Some((View::Files, None));
            shown(repo, target, None)
        }
        Opens::Revision { repo, target, sha } => {
            ui.session.going = Some((View::Diff, Some(sha.clone())));
            shown(repo, target, Some(sha))
        }
    }
}

/// A click on the logs view's range picker.
fn logs(target: &Target, ui: &mut Ui, hits: &Hits) -> Option<Vec<Command>> {
    match target {
        Target::LogRange => {
            let under = hits.rect_of(target)?;
            ui.overlay = Some(Overlay::Menu(Menu {
                at: (under.x, under.bottom()),
                corner: Corner::TopLeft,
                opened: Default::default(),
                acts: Vec::new(),
                of: Of::LogRanges,
            }));
            Some(Vec::new())
        }
        _ => None,
    }
}

/// A range picked for the logs shown; they open again from there.
pub(super) fn ranged(ui: &mut Ui, at: usize) {
    let picked = groove_types::LogRange::OFFERED.get(at);
    if let (Some(tab), Some(range)) = (ui.session.resources.tab_mut(), picked) {
        (tab.logs.range, tab.logs.following) = (*range, true);
    }
}

/// A click on an open object's row, or inside the object. False for any other target.
fn tabbed(target: &Target, held: &mut ResourcesUi) -> bool {
    match target {
        Target::ResourceOpen(link) => held.open((**link).clone()),
        Target::ResourceTab(at) => (held.showing, held.typing) = (Some(*at), false),
        Target::ResourceClose(at) => held.close(*at),
        _ => {
            let Some(tab) = held.tab_mut() else {
                return false;
            };
            match target {
                Target::ResourceView(view) => tab.show(*view),
                Target::SchemaField(path) => {
                    let key = crate::views::session::resources::schema_key(path);
                    let open = tab.toggled.get(&key).copied().unwrap_or(false);
                    tab.toggled.insert(key, !open);
                }
                Target::LogSource(source) => tab.logs.source = Some(source.clone()),
                Target::LogPrevious(previous) => tab.logs.previous = *previous,
                Target::LogFollow => tab.logs.following = true,
                Target::ArgoSearch => tab.argo.typing = true,
                Target::ArgoFilter(filter) => {
                    (tab.argo.filter, tab.place) = (Some(*filter), Default::default());
                    tab.toggled.clear();
                }
                Target::ResourceFold(key, shut) => tab.fold(key, *shut),
                Target::ResourceSection(section) => {
                    groove_types::toggle(&mut tab.shut, *section);
                }
                _ => return false,
            }
        }
    }
    true
}

/// A press on a column's edge holds it, at the width its header was drawn.
pub(super) fn held(
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    (label, x): (String, f32),
) -> Vec<Command> {
    let open = app.session.selected();
    let held = &ui.session.resources;
    let table = match held.tab() {
        Some(_) => Some(Columns::Tab),
        None => open
            .and_then(|open| resources::kind(app, open, held).map(|one| Columns::Kind(one.plural))),
    };
    let header = hits.rect_of(&Target::ResourceSort(label.clone()));
    if let (Some(table), Some(header)) = (table, header) {
        hold(ui, table, label, (x, header.w));
    }
    Vec::new()
}

/// A view picked in a pane pinned to one: the pane moves to it, the object's own view kept.
fn viewed(target: &Target, ui: &mut Ui) -> Option<Vec<Command>> {
    let Target::ResourceView(view) = target else {
        return None;
    };
    let View::Kubernetes(Some(_)) = ui.session.view else {
        return None;
    };
    ui.session.view = View::Kubernetes(Some(*view));
    Some(Vec::new())
}
