//! argocd-server on the hub, reached through its API server's service proxy on the argocd CLI's login.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use groove_kube::{Client, Proxied};
use groove_types::{Error, ErrorKind, ResourceHealth, Result};

/// Each resource's health as last read, or what stopped the read, as shown.
pub type Treed = std::result::Result<Vec<ResourceHealth>, String>;

/// The Application, by the hub context it stands on, its namespace and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgoApp {
    pub hub: String,
    pub namespace: String,
    pub name: String,
}

/// The hub's client, argocd-server behind its API server, and the CLI's login.
pub struct Opened {
    client: Client,
    to: Proxied,
    pub server: String,
    home: PathBuf,
    token: groove_argocd::Token,
}

impl Opened {
    pub async fn of((paths, home): (&[PathBuf], &Path), app: &ArgoApp) -> Result<Self> {
        let (server, token) = groove_token::argocd(home).await?;
        let client = Client::shared(paths, &app.hub).await.map_err(unreached)?;
        let to = reach(&client).await?;
        Ok(Self {
            client,
            to,
            server,
            home: home.to_path_buf(),
            token,
        })
    }

    /// The body `path` answers on argocd-server, asked again once on a refreshed login when refused.
    pub async fn get(&mut self, path: &str) -> Result<String> {
        let body = match self.got(path).await {
            Err(e) if login_refused(&e) => {
                self.refresh().await?;
                self.got(path).await
            }
            other => other,
        };
        body.map_err(|e| self.failed(e))
    }

    /// The answer to `body` posted to `path`, asked again once on a refreshed login when refused.
    pub async fn post(&mut self, path: &str, body: Vec<u8>) -> Result<String> {
        let answer = match self.posted(path, body.clone()).await {
            Err(e) if login_refused(&e) => {
                self.refresh().await?;
                self.posted(path, body).await
            }
            other => other,
        };
        answer.map_err(|e| self.failed(e))
    }

    async fn posted(
        &self,
        path: &str,
        body: Vec<u8>,
    ) -> std::result::Result<String, groove_kube::Error> {
        let cookie = self.token.cookie();
        let headers = [("Cookie", cookie.as_str())];
        self.client.proxy_post(&self.to, path, &headers, body).await
    }

    async fn got(&self, path: &str) -> std::result::Result<String, groove_kube::Error> {
        let cookie = self.token.cookie();
        let headers = [("Cookie", cookie.as_str())];
        self.client.proxy_get(&self.to, path, &headers).await
    }

    pub async fn lines(
        &self,
        path: &str,
    ) -> std::result::Result<
        impl futures_util::Stream<Item = std::result::Result<String, groove_kube::Error>> + use<>,
        groove_kube::Error,
    > {
        let cookie = self.token.cookie();
        let headers = [("Cookie", cookie.as_str())];
        self.client.proxy_lines(&self.to, path, &headers).await
    }

    /// The token the CLI refreshes in place of the one refused.
    pub async fn refresh(&mut self) -> Result<()> {
        let refreshed = groove_token::argocd_refreshed(&self.home, &self.token).await;
        let (server, token) = refreshed?;
        (self.server, self.token) = (server, token);
        Ok(())
    }

    /// What a request through the proxy came to; argocd-server unreached is found again next time.
    pub fn failed(&self, error: groove_kube::Error) -> Error {
        let unreached = matches!(
            error,
            groove_kube::Error::Unreachable { .. }
                | groove_kube::Error::Api {
                    status: 502..=504,
                    ..
                }
        );
        if unreached && let Ok(mut all) = REACHED.lock() {
            all.remove(self.client.context());
        }
        let kind = if unreached {
            ErrorKind::Io
        } else {
            ErrorKind::Invalid
        };
        refused(&self.server, Error::new(kind, error.to_string()))
    }

    /// What Argo CD said, with how to sign in again when it refused the session.
    pub fn refused(&self, why: Error) -> Error {
        refused(&self.server, why)
    }

    pub async fn read(&mut self, app: &ArgoApp) -> Result<Vec<ResourceHealth>> {
        let path = groove_argocd::tree_path(&app.namespace, &app.name, false);
        let body = self.get(&path).await?;
        groove_argocd::health(&body).map_err(|why| refused(&self.server, why))
    }
}

/// Argo CD's 401 through the hub, as a read or a stream reports it; not the hub's own.
pub fn login_refused(error: &groove_kube::Error) -> bool {
    let said = match error {
        groove_kube::Error::Api {
            status: 401,
            message,
            ..
        } => message,
        groove_kube::Error::Refused { detail, .. } => detail,
        _ => return false,
    };
    !groove_kube::Error::own_refusal(401, said)
}

fn refused(server: &str, why: Error) -> Error {
    let session = [
        "no session information",
        "token is expired",
        "invalid session",
    ];
    match session.iter().any(|one| why.message.contains(one)) {
        true => Error::new(
            why.kind,
            format!(
                "Argo CD refused the login ({}): run argocd login {server} --sso",
                why.message
            ),
        ),
        false => why,
    }
}

/// The hub unreached, or a call to it that failed on the way.
fn unreached(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::Io, error.to_string())
}

/// argocd-server on each hub, found once per run.
static REACHED: std::sync::Mutex<BTreeMap<String, Proxied>> =
    std::sync::Mutex::new(BTreeMap::new());

/// argocd-server on the hub, from what was found before or found now.
async fn reach(client: &Client) -> Result<Proxied> {
    let held = REACHED
        .lock()
        .ok()
        .and_then(|all| all.get(client.context()).cloned());
    if let Some(to) = held {
        return Ok(to);
    }
    let to = found(client).await?;
    if let Ok(mut all) = REACHED.lock() {
        all.insert(client.context().to_string(), to.clone());
    }
    Ok(to)
}

/// The one argocd-server Service; two or more refused.
pub fn only(mut found: Vec<groove_kube::Found>) -> Result<groove_kube::Found> {
    match found.len() {
        0 => Err(Error::not_found("no argocd-server Service on the hub")),
        1 => Ok(found.remove(0)),
        _ => {
            let at: Vec<String> = found
                .iter()
                .map(|one| format!("{}/{}", one.namespace, one.name))
                .collect();
            Err(Error::invalid(format!(
                "more than one Service is labelled argocd-server on the hub ({}): Groove sends no token to either",
                at.join(", ")
            )))
        }
    }
}

/// argocd-server's Service on the hub, on plain HTTP when Argo CD serves no TLS itself.
async fn found(client: &Client) -> Result<Proxied> {
    let found = client.services(groove_argocd::SERVER_LABEL).await;
    let found = only(found.map_err(unreached)?)?;
    let insecure = client
        .config_value(&found.namespace, "argocd-cmd-params-cm", "server.insecure")
        .await
        .map_err(unreached)?;
    let (scheme, named, default) = match insecure.as_deref() == Some("true") {
        true => ("http", "http", 80),
        false => ("https", "https", 443),
    };
    let port = found.ports.iter().find(|(name, _)| name == named);
    Ok(Proxied {
        namespace: found.namespace.clone(),
        name: found.name.clone(),
        scheme: scheme.into(),
        port: port.map_or(default, |(_, port)| *port),
    })
}
