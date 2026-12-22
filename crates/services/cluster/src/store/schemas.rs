//! Each kind's fields by context, read once from its OpenAPI document.

use groove_types::{KubeKind, SchemaField};

use super::Store;

impl Store {
    pub fn schema(&self, context: &str, kind: &KubeKind) -> Option<&[SchemaField]> {
        let key = (context.to_string(), kind.clone());
        self.schemas.get(&key)?.as_deref()
    }

    /// The read of `kind`'s fields begun; false when it is out or done already.
    pub fn begin_schema(&mut self, context: &str, kind: &KubeKind) -> bool {
        let key = (context.to_string(), kind.clone());
        if self.schemas.contains_key(&key) {
            return false;
        }
        self.schemas.insert(key, None);
        true
    }

    /// The fields read; a failed read is let go of, for the next to try again.
    pub fn set_schema(&mut self, context: &str, kind: &KubeKind, fields: Option<Vec<SchemaField>>) {
        let key = (context.to_string(), kind.clone());
        self.discovered = super::stamps::tick();
        match fields {
            Some(fields) => drop(self.schemas.insert(key, Some(fields))),
            None => drop(self.schemas.remove(&key)),
        }
    }
}
