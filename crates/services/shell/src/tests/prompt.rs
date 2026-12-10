//! The prompt line: who, where, and on which cluster.

use std::path::Path;

use crate::{Reported, prompt};

const KUBECONFIG: &str = "apiVersion: v1
kind: Config
clusters:
- {name: hub, cluster: {server: 'https://hub.example'}}
contexts:
- {name: prod, context: {cluster: hub, namespace: pricing}}
- {name: lab, context: {cluster: hub}}
current-context: prod
";

fn at<'a>(home: &'a Path, cwd: Option<&'a str>, kubeconfig: Option<&'a str>) -> Reported<'a> {
    Reported {
        user: "me",
        home,
        cwd,
        kubeconfig,
    }
}

#[tokio::test]
async fn the_line_names_the_user_the_folder_and_the_current_context() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config");
    std::fs::write(&file, KUBECONFIG).unwrap();
    let file = file.display().to_string();
    let line = prompt(at(dir.path(), Some("/srv/groove/crates/ui"), Some(&file))).await;
    assert_eq!(line.user, "me");
    assert_eq!(line.dir, "ui");
    assert_eq!(line.kube, Some(("prod".into(), "pricing".into())));
}

#[tokio::test]
async fn home_and_root_read_as_themselves_and_no_kubeconfig_is_no_context() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().display().to_string();
    let line = prompt(at(dir.path(), Some(&home), None)).await;
    assert_eq!((line.dir.as_str(), line.kube), ("~", None));
    let root = prompt(at(dir.path(), Some("/"), None)).await;
    assert_eq!(root.dir, "/");
}

#[tokio::test]
async fn a_context_with_no_namespace_is_on_default() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config");
    let lab = KUBECONFIG.replace("current-context: prod", "current-context: lab");
    std::fs::write(&file, lab).unwrap();
    let file = file.display().to_string();
    let line = prompt(at(dir.path(), None, Some(&file))).await;
    assert_eq!(line.kube, Some(("lab".into(), "default".into())));
}
