//! What the layout reads from the state each frame, and what ends when the selection moves.

use groove_controllers::AppState;
use groove_types::SessionId;

use crate::views::session::View;
use crate::{Overlay, Ui};

impl Ui {
    /// Reads the layout's state, drops what a move left, lands a pending mode, and leaves Kubernetes with no cluster.
    pub fn settle(&mut self, app: &AppState) {
        let shells = app
            .session
            .selected
            .as_ref()
            .and_then(|one| app.shell.shells(one));
        self.session.terminals = shells.is_some_and(|one| !one.tabs.is_empty());
        self.session.reading = app.workspace.commit.is_some();
        self.review(app);
        self.sheeted(app);
        self.kept_resources(app);
        self.moved(app);
        self.session.arrive(app);
        self.offered(app);
        self.session.resources.pinned = self.session.pinned();
        if self.session.folded && self.focus == crate::Focus::Sidebar {
            self.focus = crate::Focus::Workspace;
        }
        self.unfound();
        self.refound(app);
        crate::views::session::diff::blocks::follow(self, app);
    }

    /// A session waiting on a cluster write stands on the Diff until it is answered, then goes back.
    fn review(&mut self, app: &AppState) {
        let Some(selected) = app.session.selected.clone() else {
            return;
        };
        let activity = app.agent.activity(&selected);
        let asks = activity.map(|one| one.asks.as_slice()).unwrap_or_default();
        let waiting = asks
            .iter()
            .find(|one| one.reviewed)
            .map(|one| one.id.clone());
        self.session.reviewing = waiting.is_some();
        let held = self.session.left.as_ref();
        let left = held.filter(|(one, _)| *one == selected);
        let Some(id) = waiting else {
            if let Some((_, mode)) = left {
                self.session.view = *mode;
                self.session.left = None;
            }
            return;
        };
        if left.is_none() {
            self.session.left = Some((selected, self.session.view));
        }
        self.session.pick(View::Diff);
        self.close(|one| matches!(one, Overlay::Examining(asked) if *asked == id));
    }

    /// The sheet shows the selected session's write only: it closes on one of another session's,
    /// and opens on arriving at a session that asks.
    fn sheeted(&mut self, app: &AppState) {
        let selected = app.session.selected.clone();
        let arrived = std::mem::replace(&mut self.session.sheeted, selected.clone()) != selected;
        let shown = self.examining().cloned();
        if shown.is_some_and(|id| crate::views::session::sheet::found(app, &id).is_none()) {
            self.close(|one| matches!(one, Overlay::Examining(_)));
        }
        let asks = selected.as_ref().and_then(|one| app.agent.activity(one));
        let first = asks.and_then(|one| one.asks.iter().find(|ask| !ask.reviewed));
        if let Some(ask) = first.filter(|_| arrived && self.overlay.is_none()) {
            self.examine(ask.id.clone());
        }
    }

    /// The find bar lets go of the keys on a mode change, and while no bar is drawn.
    fn unfound(&mut self) {
        let session = &mut self.session;
        let moved = std::mem::replace(&mut session.settled, session.view) != session.view;
        let hidden = moved || !session.finds();
        if let Some(find) = session.find.as_mut().filter(|_| hidden) {
            find.typing = false;
        }
    }

    /// The find bar's matches read again once what they were read from changed.
    fn refound(&mut self, app: &AppState) {
        use crate::views::session::find::{found, read_of};
        let Some(find) = self.session.find.as_ref() else {
            return;
        };
        let now = read_of(app, self);
        if find.read == now || find.query.is_empty() {
            return;
        }
        let (view, query) = (find.view, find.query.text().to_string());
        let hits = found(app, self, view, &query);
        if let Some(find) = self.session.find.as_mut() {
            find.at = find.at.min(hits.len().saturating_sub(1));
            (find.hits, find.read) = (hits, now);
        }
    }

    /// A question or a draft about the worktree, or the session, left behind, dropped; the Kubernetes mode's state kept per session.
    fn moved(&mut self, app: &AppState) {
        let session = app.session.selected.clone();
        let worktree = app.session.selected_worktree().map(|one| one.id.clone());
        let now = (session, worktree);
        let was = std::mem::replace(&mut self.session.seen, now.clone());
        if was == now {
            return;
        }
        (self.session.naming, self.session.noting) = (None, None);
        let session_left = was.0 != now.0;
        if session_left {
            (self.session.going, self.session.revealing) = (None, None);
            (self.agent.reading, self.agent.scroll) = (None, 0.0);
            self.session.graphs = Default::default();
        }
        if session_left {
            self.swap_resources(was.0.clone(), now.0.clone());
            self.swap_halves(was.0, now.0.clone());
        }
        let ends = |one: &Overlay| match one {
            Overlay::Losing(_) | Overlay::Menu(_) => true,
            Overlay::Finder(_) => session_left,
            _ => false,
        };
        if self.overlay.as_ref().is_some_and(ends) {
            self.overlay = None;
        }
    }

    /// Each open session's Kubernetes tab under its id.
    fn kept_resources(&mut self, app: &AppState) {
        let resources_of = &mut self.session.resources_of;
        resources_of.retain(|id, _| app.session.get(id).is_some());
        let halves_of = &mut self.session.halves_of;
        halves_of.retain(|id, _| app.session.get(id).is_some());
    }

    fn swap_resources(&mut self, was: Option<SessionId>, now: Option<SessionId>) {
        let Some(was) = was else {
            return;
        };
        let session = &mut self.session;
        let mut left = std::mem::take(&mut session.resources);
        left.typing = false;
        session.resources_of.insert(was, left);
        let back = now.and_then(|id| session.resources_of.remove(&id));
        session.resources = back.unwrap_or_default();
    }

    /// A mode no longer offered leaves the middle: the other half takes it whole, else the Agent.
    fn offered(&mut self, app: &AppState) {
        if app.session.selected().is_none() {
            return;
        }
        let offered = View::offered(app);
        let session = &mut self.session;
        if session
            .halves
            .is_some_and(|one| !one.other.stands(&offered))
        {
            session.halves = None;
        }
        if !session.view.stands(&offered) {
            session.view = session.halves.take().map_or(View::Agent, |one| one.other);
        }
    }

    /// A split session keeps its split and its mode with the keys until it is selected again.
    fn swap_halves(&mut self, was: Option<SessionId>, now: Option<SessionId>) {
        let session = &mut self.session;
        if let Some(was) = was
            && let Some(halves) = session.halves.take()
        {
            session.halves_of.insert(was, (session.view, halves));
        }
        if let Some((mode, halves)) = now.and_then(|id| session.halves_of.remove(&id)) {
            (session.view, session.halves) = (mode, Some(halves));
        }
    }
}
