//! A user's shell in a pod: `kubectl exec` typed into the session's terminal and run.

use groove_cluster_service::{Exec, RUNS, SHELL, writable};
use groove_types::{SessionId, Target};

use crate::cluster::writes::allowed;
use crate::{AppState, Services, Spawner};

/// The size the terminal starts at when the session has none, before the drawer fits it.
const SIZE: (u16, u16) = (80, 24);

/// A shell in the pod's container; a read-only context or an unheld namespace refuses it.
pub(super) fn shell(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, pod, container): (SessionId, Target, Option<String>),
) {
    let checked = allowed(state, &session, &pod.context)
        .and_then(|allowed| writable(&pod, allowed.read_only, &allowed.held));
    if let Err(e) = checked {
        return state.failed(e);
    }
    let exec = Exec {
        context: pod.context.clone(),
        namespace: pod.namespace.clone().unwrap_or_default(),
        pod: pod.name,
        container,
        command: SHELL.map(str::to_string).to_vec(),
        timeout: RUNS,
    };
    match exec.line() {
        Ok(line) => super::typed(state, services, spawner, (session, line + "\r"), SIZE),
        Err(e) => state.failed(e),
    }
}
