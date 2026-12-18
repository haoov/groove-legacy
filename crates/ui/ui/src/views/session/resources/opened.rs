//! The objects open in tabs of their own.

use std::sync::Arc;

use groove_controllers::AppState;
use groove_types::{Described, FollowKey, KubeKind};

/// Where an object stands: enough to follow it and to open its tab.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    pub context: String,
    pub kind: KubeKind,
    pub namespace: Option<String>,
    pub name: String,
}

impl Link {
    pub fn key(&self) -> FollowKey {
        FollowKey::named(
            &self.context,
            &self.kind,
            self.namespace.as_deref(),
            &self.name,
        )
    }

    /// Its context, namespace and name: a pod's usage and an Application's windows are kept so.
    pub fn pod(&self) -> groove_controllers::cluster_service::Named {
        let namespace = self.namespace.clone().unwrap_or_default();
        (self.context.clone(), namespace, self.name.clone())
    }

    /// The object as last read, once its watcher has listed it.
    pub fn read<'a>(&self, app: &'a AppState) -> Option<&'a Arc<Described>> {
        app.cluster.store.object(&self.key())
    }
}

/// What a ctrl+click on a value opens: an object's tab, a repo in the session, or one of its commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opens {
    Object(Link),
    Repo {
        repo: String,
        target: String,
    },
    Revision {
        repo: String,
        target: String,
        sha: String,
    },
}

/// A part of the described view, which folds under its heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Section {
    Operation,
    Conditions,
    Summary,
    Sync,
    Policy,
    Relations,
    Containers,
    Labels,
    Annotations,
    Events,
}

/// One object's tab: which view, what is folded, how far down.
#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    pub link: Link,
    pub view: super::ObjectView,
    pub logs: super::LogsUi,
    pub argo: groove_types::Stamped<super::ArgoUi>,
    /// The column the rows of each group sort by, and whether descending.
    pub sort: groove_types::Stamped<Option<(String, bool)>>,
    /// The groups and rows folded against how they start.
    pub toggled: groove_types::Stamped<std::collections::BTreeMap<String, bool>>,
    /// The sections folded shut; the annotations, the relations and the events until opened.
    pub shut: groove_types::Stamped<std::collections::BTreeSet<Section>>,
    pub place: crate::views::grid::Place,
    /// How far the YAML is scrolled sideways.
    pub across: f32,
    pub counted: crate::views::grid::Counted,
    pub(crate) sheet: super::tab::Kept,
}

impl Opened {
    pub fn new(link: Link) -> Self {
        Self {
            link,
            view: super::ObjectView::Describe,
            logs: super::LogsUi::default(),
            argo: Default::default(),
            sort: Default::default(),
            toggled: Default::default(),
            shut: std::collections::BTreeSet::from([
                Section::Annotations,
                Section::Relations,
                Section::Events,
            ])
            .into(),
            place: Default::default(),
            across: 0.0,
            counted: Default::default(),
            sheet: Default::default(),
        }
    }

    /// `view` shown from its top.
    pub fn show(&mut self, view: super::ObjectView) {
        (self.view, self.place) = (view, Default::default());
    }

    /// `key` turned the other way from how it was drawn, `shut` or open.
    pub fn fold(&mut self, key: &str, shut: bool) {
        self.toggled.insert(key.to_string(), !shut);
    }

    /// Whether `key` stands folded: as the user left it, else as it starts.
    pub fn folded(&self, key: &str, folds: bool) -> bool {
        self.toggled.get(key).copied().unwrap_or(folds)
    }
}

impl super::ResourcesUi {
    /// The object's tab shown, opened first unless it is open already.
    pub fn open(&mut self, link: Link) {
        let at = match self.opened.iter().position(|one| one.link == link) {
            Some(at) => at,
            None => {
                self.opened.push(Opened::new(link));
                self.opened.len() - 1
            }
        };
        (self.showing, self.typing) = (Some(at), false);
    }

    /// The tab at `at` closed; the one before it shows, or the list.
    pub fn close(&mut self, at: usize) {
        if at >= self.opened.len() {
            return;
        }
        self.opened.remove(at);
        self.showing = match self.showing {
            Some(shown) if shown > at => Some(shown - 1),
            Some(shown) if shown == at => at.checked_sub(1),
            other => other,
        };
    }

    /// What a row of an open object's menu closes: it, the others, or all.
    pub fn closed(&mut self, at: usize, act: Option<crate::views::overlays::actions::Act>) {
        use crate::views::overlays::actions::Act;
        match act {
            Some(Act::Close) => self.close(at),
            Some(Act::CloseOthers) if at < self.opened.len() => {
                let kept = self.opened.swap_remove(at);
                self.showing = self.showing.map(|_| 0);
                self.opened = vec![kept].into();
            }
            Some(Act::CloseAll) => (self.opened, self.showing) = (Vec::new().into(), None),
            _ => {}
        }
    }

    pub fn tab(&self) -> Option<&Opened> {
        self.opened.get(self.showing?)
    }

    pub fn tab_mut(&mut self) -> Option<&mut Opened> {
        self.opened.get_mut(self.showing?)
    }

    /// How far down the panel shown is scrolled: the object's tab, or the list. A scroll of logs stops following.
    pub fn scroll_mut(&mut self) -> &mut f32 {
        let at = self.showing.filter(|at| *at < self.opened.len());
        match at {
            Some(at) => {
                let tab = &mut self.opened[at];
                tab.logs.following &= tab.view != super::ObjectView::Logs;
                &mut tab.place.scroll
            }
            None => &mut self.place.scroll,
        }
    }

    /// How far down the panel shown is scrolled; past the end while its logs follow.
    pub fn scroll(&self) -> f32 {
        match self.tab() {
            Some(one) if one.view == super::ObjectView::Logs && one.logs.following => f32::MAX,
            Some(one) => one.place.scroll,
            None => self.place.scroll,
        }
    }

    /// How far the YAML shown is scrolled sideways, or the list.
    pub fn across(&self) -> f32 {
        self.tab().map_or(self.across, |one| one.across)
    }

    pub fn across_mut(&mut self) -> &mut f32 {
        let at = self.showing.filter(|at| *at < self.opened.len());
        match at {
            Some(at) => &mut self.opened[at].across,
            None => &mut self.across,
        }
    }
}
