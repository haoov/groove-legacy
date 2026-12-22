//! A kind's fields read out of an OpenAPI v3 document.

use groove_types::KubeKind;

fn deployment() -> KubeKind {
    KubeKind {
        group: "apps".into(),
        version: "v1".into(),
        kind: "Deployment".into(),
        plural: "deployments".into(),
        namespaced: true,
        watchable: true,
        short_names: vec!["deploy".into()],
    }
}

#[test]
fn a_kind_s_fields_nest_by_reference_with_their_types_and_what_is_required() {
    let doc = serde_json::json!({ "components": { "schemas": {
        "io.k8s.api.apps.v1.Deployment": {
            "x-kubernetes-group-version-kind": [{ "group": "apps", "version": "v1", "kind": "Deployment" }],
            "properties": {
                "spec": { "allOf": [{ "$ref": "#/components/schemas/io.k8s.api.apps.v1.DeploymentSpec" }], "description": "The desired behaviour." }
            }
        },
        "io.k8s.api.apps.v1.DeploymentSpec": {
            "required": ["selector"],
            "properties": {
                "replicas": { "type": "integer", "description": "Number of pods." },
                "selector": { "$ref": "#/components/schemas/io.k8s.api.apps.v1.Selector" },
                "labels": { "type": "object", "additionalProperties": { "type": "string" } },
                "steps": { "type": "array", "items": { "$ref": "#/components/schemas/io.k8s.api.apps.v1.DeploymentSpec" } }
            }
        },
        "io.k8s.api.apps.v1.Selector": { "description": "A label query.", "properties": {} }
    }}});
    let fields = crate::schema::fields_of(&doc, &deployment());
    let spec = &fields[0];
    assert_eq!(
        (spec.name.as_str(), spec.ty.as_str()),
        ("spec", "DeploymentSpec")
    );
    assert_eq!(spec.description, "The desired behaviour.");
    let field = |name: &str| spec.fields.iter().find(|one| one.name == name).expect(name);
    assert_eq!(field("replicas").ty, "integer");
    assert!(field("selector").required && !field("replicas").required);
    assert_eq!(
        field("selector").description,
        "A label query.",
        "the referred schema's words"
    );
    assert_eq!(field("labels").ty, "map[string]string");
    assert_eq!(field("steps").ty, "[]DeploymentSpec");
    assert!(
        field("steps").fields.is_empty(),
        "a schema already open stops the tree"
    );
}
