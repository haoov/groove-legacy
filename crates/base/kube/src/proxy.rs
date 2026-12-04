//! A service inside the cluster, reached through the API server's service proxy.

use futures_util::Stream;
use k8s_openapi::api::authorization::v1::{
    ResourceAttributes, SelfSubjectAccessReview, SelfSubjectAccessReviewSpec,
};
use k8s_openapi::api::core::v1::{ConfigMap, Service};
use kube::Api;
use kube::api::{ListParams, PostParams};

use crate::{Client, Error, Result};

/// A service by namespace, name and the port it is reached on, with its scheme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proxied {
    pub namespace: String,
    pub name: String,
    pub scheme: String,
    pub port: u16,
}

/// A service found: where it stands, its ports by name, and its labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub namespace: String,
    pub name: String,
    pub ports: Vec<(String, u16)>,
    pub labels: Vec<(String, String)>,
}

fn found(service: Service) -> Found {
    let metadata = service.metadata;
    let ports = service.spec.and_then(|spec| spec.ports).unwrap_or_default();
    Found {
        namespace: metadata.namespace.unwrap_or_default(),
        name: metadata.name.unwrap_or_default(),
        ports: ports
            .into_iter()
            .filter_map(|one| Some((one.name.unwrap_or_default(), u16::try_from(one.port).ok()?)))
            .collect(),
        labels: metadata.labels.unwrap_or_default().into_iter().collect(),
    }
}

impl Proxied {
    fn uri(&self, path: &str) -> String {
        let (namespace, name) = (&self.namespace, &self.name);
        let (scheme, port) = (&self.scheme, self.port);
        format!("/api/v1/namespaces/{namespace}/services/{scheme}:{name}:{port}/proxy{path}")
    }
}

impl Client {
    /// Every service in any namespace whose labels match `selector`.
    pub async fn services(&self, selector: &str) -> Result<Vec<Found>> {
        let api: Api<Service> = Api::all(self.inner.clone());
        let params = ListParams::default().labels(selector);
        let listed = self
            .answered(async {
                let asked = api.list(&params).await;
                asked.map_err(|e| Error::of(&self.context, e))
            })
            .await?;
        Ok(listed.items.into_iter().map(found).collect())
    }

    /// Whether the signed-in user may `get` the proxy of the service `name` in `namespace`.
    pub async fn may_proxy(&self, namespace: &str, name: &str) -> Result<bool> {
        let api: Api<SelfSubjectAccessReview> = Api::all(self.inner.clone());
        let review = SelfSubjectAccessReview {
            spec: SelfSubjectAccessReviewSpec {
                resource_attributes: Some(ResourceAttributes {
                    namespace: Some(namespace.to_string()),
                    verb: Some("get".into()),
                    resource: Some("services".into()),
                    subresource: Some("proxy".into()),
                    name: Some(name.to_string()),
                    ..ResourceAttributes::default()
                }),
                ..SelfSubjectAccessReviewSpec::default()
            },
            ..SelfSubjectAccessReview::default()
        };
        let made = self
            .answered(async {
                let asked = api.create(&PostParams::default(), &review).await;
                asked.map_err(|e| Error::of(&self.context, e))
            })
            .await?;
        Ok(made.status.is_some_and(|status| status.allowed))
    }

    /// One key of a ConfigMap; none when the map or the key is missing.
    pub async fn config_value(
        &self,
        namespace: &str,
        name: &str,
        key: &str,
    ) -> Result<Option<String>> {
        let api: Api<ConfigMap> = Api::namespaced(self.inner.clone(), namespace);
        let found = self
            .answered(async {
                let asked = api.get_opt(name).await;
                asked.map_err(|e| Error::of(&self.context, e))
            })
            .await?;
        Ok(found.and_then(|map| map.data?.remove(key)))
    }

    /// The body `path` answers on the service, with `headers` added.
    pub async fn proxy_get(
        &self,
        to: &Proxied,
        path: &str,
        headers: &[(&str, &str)],
    ) -> Result<String> {
        let request = request(http::Request::get(to.uri(path)), headers, Vec::new())?;
        self.answered(async {
            let asked = self.inner.request_text(request).await;
            asked.map_err(|e| Error::proxied(&self.context, e))
        })
        .await
    }

    /// The answer to `body` posted as JSON to `path` on the service, with `headers` added.
    pub async fn proxy_post(
        &self,
        to: &Proxied,
        path: &str,
        headers: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Result<String> {
        let asked = http::Request::post(to.uri(path)).header("Content-Type", "application/json");
        let request = request(asked, headers, body)?;
        self.answered(async {
            let asked = self.inner.request_text(request).await;
            asked.map_err(|e| Error::proxied(&self.context, e))
        })
        .await
    }

    /// The lines `path` streams from the service as they come, with `headers` added.
    pub async fn proxy_lines(
        &self,
        to: &Proxied,
        path: &str,
        headers: &[(&str, &str)],
    ) -> Result<impl Stream<Item = Result<String>> + use<>> {
        let asked = http::Request::get(to.uri(path));
        let quiet = Some(crate::watch::QUIET);
        self.lines(request(asked, headers, Vec::new())?, quiet)
            .await
    }
}

fn request(
    mut asked: http::request::Builder,
    headers: &[(&str, &str)],
    body: Vec<u8>,
) -> Result<http::Request<Vec<u8>>> {
    for (name, value) in headers {
        asked = asked.header(*name, *value);
    }
    asked
        .body(body)
        .map_err(|e| Error::Kubeconfig(e.to_string()))
}
