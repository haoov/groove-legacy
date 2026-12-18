//! Each Application's resource health from Argo CD, followed while something reads it.

use std::collections::{BTreeMap, BTreeSet};

use groove_argo_client::Treed;
use groove_objects::Stop;
use groove_types::{AppResource, ResourceHealth};

use super::follows::Named;
use super::stamps::tick;

/// A resource as Argo CD names it: group, kind, namespace and name.
type Resource = (String, String, String, String);

fn named(one: &ResourceHealth) -> Resource {
    let namespace = one.namespace.clone().unwrap_or_default();
    (
        one.group.clone(),
        one.kind.clone(),
        namespace,
        one.name.clone(),
    )
}

#[derive(Debug, Default)]
pub struct Trees {
    streams: super::leases::Leases<Named, Option<Treed>>,
    stamps: super::Stamps<Named>,
    /// Each resource's revision, moved only when its own health read changes.
    resources: BTreeMap<Named, BTreeMap<Resource, u64>>,
}

impl Trees {
    /// The health last read, or what stopped the read; none before the first answer.
    pub fn get(&self, app: &Named) -> Option<&Treed> {
        self.streams.get(app)?.as_ref()
    }

    /// The revision of `app`'s last read that changed.
    pub fn stamp(&self, app: &Named) -> u64 {
        self.stamps.get(app)
    }

    /// The revision of `one`'s health in `app`.
    pub fn health_stamp(&self, app: &Named, one: &AppResource) -> u64 {
        let namespace = one.namespace.clone().unwrap_or_default();
        let key = (
            one.group.clone(),
            one.kind.clone(),
            namespace,
            one.name.clone(),
        );
        let held = self.resources.get(app).and_then(|all| all.get(&key));
        held.copied().unwrap_or_default()
    }

    pub fn read_by<'a>(&'a self, reader: &'a str) -> impl Iterator<Item = &'a Named> {
        self.streams.read_by(reader)
    }

    /// `reader` reads `app`; the stop of a stream to start, when none ran for it.
    pub fn lease(&mut self, app: &Named, reader: &str) -> Option<&Stop> {
        self.streams.lease(app, reader, || None)
    }

    pub fn release(&mut self, reader: &str) -> Vec<(Named, u64)> {
        self.streams.release(reader)
    }

    pub fn drop_unread(&mut self, app: &Named, released: u64) {
        self.streams.drop_unread(app, released);
        if self.streams.get(app).is_none() {
            self.resources.remove(app);
        }
    }

    /// A tree, or a refusal, of a stream still held; one dropped meanwhile is ignored.
    pub fn apply(&mut self, app: &Named, read: Treed) {
        let Some(held) = self.streams.get_mut(app) else {
            return;
        };
        if held.as_ref() == Some(&read) {
            return;
        }
        let moved = changed(held.as_ref(), &read);
        *held = Some(read);
        self.stamps.touch(app.clone());
        let counters = self.resources.entry(app.clone()).or_default();
        for one in moved {
            counters.insert(one, tick());
        }
    }
}

/// The resources whose health differs between `was` and `now`.
fn changed(was: Option<&Treed>, now: &Treed) -> BTreeSet<Resource> {
    let all = |read: Option<&Treed>| -> BTreeMap<Resource, ResourceHealth> {
        let health = read.and_then(|one| one.as_ref().ok());
        let health = health.into_iter().flatten();
        health.map(|one| (named(one), one.clone())).collect()
    };
    let (was, now) = (all(was), all(Some(now)));
    let keys = was.keys().chain(now.keys());
    keys.filter(|key| was.get(*key) != now.get(*key))
        .cloned()
        .collect()
}
