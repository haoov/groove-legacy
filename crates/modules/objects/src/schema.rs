//! A kind's fields, read from the cluster's OpenAPI v3 document of its group and version.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use groove_kube::Client;
use groove_types::{KubeKind, Result, SchemaField};
use serde_json::Value;

use crate::discovery::failed;

const DEPTH: usize = 8;

/// How long a kind's fields are read from the disk before the cluster is asked again.
const KEPT: Duration = Duration::from_secs(24 * 60 * 60);

/// The fields of `kind` as `context` serves it: from the disk while fresh, else asked and kept.
pub async fn schema(
    paths: &[PathBuf],
    context: &str,
    kind: &KubeKind,
    cache: &Path,
) -> Result<Vec<SchemaField>> {
    let file = cache.join(file_name(context, kind));
    if let Some(kept) = cached(&file).await {
        return Ok(kept);
    }
    let fields = asked(paths, context, kind).await?;
    keep(&file, &fields).await;
    Ok(fields)
}

/// A file name safe for any filesystem.
fn file_name(context: &str, kind: &KubeKind) -> String {
    let named = format!("{context}.{}.{}.{}", kind.group, kind.version, kind.kind);
    let safe: String = named
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{safe}.json")
}

async fn cached(file: &Path) -> Option<Vec<SchemaField>> {
    let meta = tokio::fs::metadata(file).await.ok()?;
    let age = SystemTime::now()
        .duration_since(meta.modified().ok()?)
        .ok()?;
    if age > KEPT {
        return None;
    }
    let text = tokio::fs::read_to_string(file).await.ok()?;
    serde_json::from_str(&text).ok()
}

/// A write that fails leaves the next read to ask the cluster.
async fn keep(file: &Path, fields: &[SchemaField]) {
    let Ok(text) = serde_json::to_string(fields) else {
        return;
    };
    if let Some(dir) = file.parent() {
        let _ = tokio::fs::create_dir_all(dir).await;
    }
    let _ = tokio::fs::write(file, text).await;
}

async fn asked(paths: &[PathBuf], context: &str, kind: &KubeKind) -> Result<Vec<SchemaField>> {
    let client = Client::shared(paths, context).await.map_err(failed)?;
    let path = match kind.group.is_empty() {
        true => format!("/openapi/v3/api/{}", kind.version),
        false => format!("/openapi/v3/apis/{}/{}", kind.group, kind.version),
    };
    let doc = client.get_object(&path).await.map_err(failed)?;
    Ok(fields_of(&doc, kind))
}

/// The fields of the schema the document gives `kind`; none when it gives it none.
pub fn fields_of(doc: &Value, kind: &KubeKind) -> Vec<SchemaField> {
    let schemas = &doc["components"]["schemas"];
    let all = schemas.as_object().into_iter().flatten();
    let Some((name, root)) = all.into_iter().find(|(_, one)| names(one, kind)) else {
        return Vec::new();
    };
    fields(schemas, root, &mut vec![name.clone()])
}

fn names(schema: &Value, kind: &KubeKind) -> bool {
    let gvks = schema["x-kubernetes-group-version-kind"]
        .as_array()
        .into_iter()
        .flatten();
    gvks.into_iter().any(|one| {
        one["group"].as_str() == Some(kind.group.as_str())
            && one["version"].as_str() == Some(kind.version.as_str())
            && one["kind"].as_str() == Some(kind.kind.as_str())
    })
}

/// Each property of `schema`, its own fields under it until the depth or a schema already open.
fn fields(schemas: &Value, schema: &Value, open: &mut Vec<String>) -> Vec<SchemaField> {
    let required: Vec<&str> = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let properties = schema["properties"].as_object().into_iter().flatten();
    properties
        .into_iter()
        .map(|(name, prop)| {
            let (ty, inner) = type_of(schemas, prop);
            let said = prop["description"].as_str().or_else(|| {
                inner
                    .as_ref()
                    .and_then(|(one, _)| one["description"].as_str())
            });
            let nested = inner.filter(|(_, named)| {
                open.len() < DEPTH && !named.as_ref().is_some_and(|one| open.contains(one))
            });
            let fields = nested.map_or_else(Vec::new, |(one, named)| {
                open.push(named.unwrap_or_default());
                let found = fields(schemas, one, open);
                open.pop();
                found
            });
            SchemaField {
                name: name.clone(),
                ty,
                required: required.contains(&name.as_str()),
                description: said.unwrap_or_default().to_string(),
                fields,
            }
        })
        .collect()
}

/// A property's type as kubectl explain writes it, and the schema its own fields stand in.
fn type_of<'a>(
    schemas: &'a Value,
    prop: &'a Value,
) -> (String, Option<(&'a Value, Option<String>)>) {
    if let Some((one, named)) = referred(schemas, prop) {
        let short = named.rsplit('.').next().unwrap_or(&named).to_string();
        return (short, Some((one, Some(named))));
    }
    match prop["type"].as_str() {
        Some("array") => {
            let (ty, inner) = type_of(schemas, &prop["items"]);
            (format!("[]{ty}"), inner)
        }
        Some("object") if prop["properties"].is_object() => ("object".into(), Some((prop, None))),
        Some("object") if prop["additionalProperties"].is_object() => {
            let (ty, inner) = type_of(schemas, &prop["additionalProperties"]);
            (format!("map[string]{ty}"), inner)
        }
        Some(ty) => (ty.to_string(), None),
        None => ("any".into(), None),
    }
}

/// The schema a `$ref`, or an `allOf` of one, points at, and its full name.
fn referred<'a>(schemas: &'a Value, prop: &'a Value) -> Option<(&'a Value, String)> {
    let at = prop["$ref"]
        .as_str()
        .or_else(|| prop["allOf"][0]["$ref"].as_str())?;
    let named = at.rsplit('/').next()?.to_string();
    let one = schemas.get(&named)?;
    Some((one, named))
}
