//! The clusters and pinned lists each session holds, written off the main thread in order.

use groove_types::{Attached, Error, Pin, SessionId, Timestamp};

use super::Service;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClusterWrite {
    Attach(Attached, Timestamp),
    Detach(Attached),
    Pin(Pin, Timestamp),
    Unpin(Pin),
}

impl Service {
    /// `writes` written in order; the first failure.
    pub async fn write_clusters(
        &self,
        id: &SessionId,
        writes: Vec<ClusterWrite>,
    ) -> Result<(), Error> {
        let mut flushed = Ok(());
        for write in writes {
            let written = match &write {
                ClusterWrite::Attach(one, now) => self.store.attach_cluster(id, one, *now).await,
                ClusterWrite::Detach(one) => self.store.detach_cluster(id, one).await,
                ClusterWrite::Pin(one, now) => self.store.pin(id, one, *now).await,
                ClusterWrite::Unpin(one) => self.store.unpin(id, one).await,
            };
            flushed = flushed.and(written.map_err(Error::from));
        }
        flushed
    }
}

impl crate::State {
    /// A place behind the cluster writes asked before.
    pub fn cluster_turn(&mut self) -> groove_sync::Turn {
        groove_sync::Turn::behind(|end| self.cluster_writes.replace(end))
    }
}
