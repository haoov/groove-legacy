//! An Application's resource health from Argo CD's API, through the hub's API server: read once, then streamed.

use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use groove_argo_client::{ArgoApp, Opened, Treed, login_refused};

use crate::Stop;
use crate::retry::Backoff;

/// Follows `app`'s tree until `stop`; each tree, or each refusal, goes through `send`.
pub fn argo_tree(
    (paths, home): (Vec<PathBuf>, PathBuf),
    app: ArgoApp,
    stop: &Stop,
    send: impl Fn(Treed) + Send + Sync + 'static,
) -> impl std::future::Future<Output = ()> + Send + 'static {
    let mut heard = stop.subscribe();
    async move {
        let mut backoff = Backoff::new();
        loop {
            let ended = tokio::select! {
                _ = heard.stopped() => return,
                ended = cycle((&paths, &home), &app, &send, &mut backoff) => ended,
            };
            if let Err(why) = ended {
                send(Err(why.message));
            }
            if !heard.rest(backoff.grow()).await {
                return;
            }
        }
    }
}

/// One read of the tree, then its stream until it ends.
async fn cycle(
    (paths, home): (&[PathBuf], &Path),
    app: &ArgoApp,
    send: &impl Fn(Treed),
    backoff: &mut Backoff,
) -> groove_types::Result<()> {
    let mut opened = Opened::of((paths, home), app).await?;
    send(Ok(opened.read(app).await?));
    let streamed = groove_argocd::tree_path(&app.namespace, &app.name, true);
    let lines = match opened.lines(&streamed).await {
        Err(e) if login_refused(&e) => {
            opened.refresh().await?;
            opened.lines(&streamed).await
        }
        other => other,
    };
    let mut lines = std::pin::pin!(lines.map_err(|e| opened.failed(e))?);
    while let Some(line) = lines.next().await {
        let line = match line {
            Ok(line) => line,
            Err(groove_kube::Error::Unreachable { .. }) => return Ok(()),
            Err(e) => return Err(opened.failed(e)),
        };
        match groove_argocd::streamed(&line) {
            Some(Ok(tree)) => {
                backoff.reset();
                send(Ok(tree))
            }
            Some(Err(why)) => return Err(opened.refused(why)),
            None => {}
        }
    }
    Ok(())
}

/// `app`'s tree read once.
pub async fn argo_tree_once(
    (paths, home): (Vec<PathBuf>, PathBuf),
    app: ArgoApp,
) -> groove_types::Result<Vec<groove_types::ResourceHealth>> {
    let mut opened = Opened::of((&paths, &home), &app).await?;
    opened.read(&app).await
}
