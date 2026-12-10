use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use groove_types::{Session, SessionId, Timestamp};

use crate::prompt::core_prompt;
use crate::session::session_file;
use crate::session::thread_of;
use crate::{Launch, Paths, Tools};

pub(crate) fn explorer() -> Session {
    Session {
        id: SessionId::new("explorer-ab12cd34"),
        title: "try the new grid".into(),
        task: None,
        created_at: Timestamp::new(0),
    }
}

pub(crate) fn paths<'a>(root: &'a Path) -> Paths<'a> {
    Paths {
        home: root,
        launch_dir: root,
        cwd: root,
        knowledge: None,
        hosts: &[],
    }
}

pub(crate) fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .map(|i| args[i + 1].as_str())
}

#[test]
fn the_session_s_conversation_is_stable_and_v5() {
    let a = thread_of("gh-groove-50");
    assert_eq!(a, thread_of("gh-groove-50"));
    assert_ne!(a, thread_of("gh-groove-51"));
    assert_eq!(a.len(), 36);
    assert_eq!(&a[14..15], "5", "version nibble");
}

#[test]
fn the_session_file_encodes_the_cwd_like_claude_code() {
    let file = session_file(
        Path::new("/home/x"),
        Path::new("/home/x/worktrees/gitlab.example.com/devops/"),
        "u",
    );
    assert_eq!(
        file,
        PathBuf::from(
            "/home/x/.claude/projects/-home-x-worktrees-gitlab-example-com-devops/u.jsonl"
        )
    );
}

#[tokio::test]
async fn a_first_launch_names_the_session_and_a_second_resumes_it() {
    let root = tempfile::tempdir().unwrap();
    let session = explorer();
    let first = Launch::plan(&session, &paths(root.path()), &[], None)
        .await
        .unwrap();
    let uuid = thread_of(session.id.as_str());
    assert_eq!(
        &first.args[..2],
        &["--session-id".to_string(), uuid.clone()]
    );

    let file = session_file(root.path(), root.path(), &uuid);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "").unwrap();
    let second = Launch::plan(&session, &paths(root.path()), &[], None)
        .await
        .unwrap();
    assert_eq!(&second.args[..2], &["--resume".to_string(), uuid]);
}

#[tokio::test]
async fn forgetting_a_session_takes_its_launch_files_and_no_other() {
    let root = tempfile::tempdir().unwrap();
    Launch::plan(&explorer(), &paths(root.path()), &[], None)
        .await
        .unwrap();
    let explorer = explorer().id;
    std::fs::write(root.path().join("gh-haoov-groove-50.mcp.json"), "{}").unwrap();
    crate::forget(root.path(), explorer.as_str()).await.unwrap();
    crate::forget(root.path(), explorer.as_str()).await.unwrap();
    let left: Vec<String> = std::fs::read_dir(root.path())
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    assert_eq!(left, ["gh-haoov-groove-50.mcp.json"]);
}

#[tokio::test]
async fn the_prompt_file_is_private_and_names_the_session() {
    let root = tempfile::tempdir().unwrap();
    let launch = Launch::plan(
        &explorer(),
        &paths(root.path()),
        &[PathBuf::from("/p/groove")],
        None,
    )
    .await
    .unwrap();
    let prompt = flag_value(&launch.args, "--append-system-prompt-file").unwrap();
    assert!(prompt.ends_with("explorer-ab12cd34.prompt.md"));
    let mode = std::fs::metadata(prompt).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let text = std::fs::read_to_string(prompt).unwrap();
    assert!(text.starts_with(
        "You are the Groove agent for session explorer-ab12cd34 (no task bound): \"try the new grid\"."
    ));
    assert_eq!(flag_value(&launch.args, "--plugin-dir"), Some("/p/groove"));
    assert!(launch.args.iter().all(|a| a != "--mcp-config"));
    assert_eq!(launch.cwd, root.path());
    assert!(
        launch
            .env
            .iter()
            .any(|(k, v)| k == "MCP_TOOL_TIMEOUT" && v == "86400000")
    );
    let kubeconfig = launch.env.iter().find(|(k, _)| k == "KUBECONFIG");
    assert_eq!(kubeconfig.map(|(_, v)| v.as_str()), Some("/dev/null"));
}

#[tokio::test]
async fn the_token_reaches_the_files_and_never_the_command_line() {
    let root = tempfile::tempdir().unwrap();
    let tools = Tools {
        sse_url: "http://127.0.0.1:41823/sse?task=explorer-ab12cd34".into(),
        token: "t00l-token".into(),
    };
    let launch = Launch::plan(&explorer(), &paths(root.path()), &[], Some(&tools))
        .await
        .unwrap();
    assert!(
        launch.args.iter().all(|a| !a.contains("t00l")),
        "{:?}",
        launch.args
    );
    let mcp = std::fs::read_to_string(flag_value(&launch.args, "--mcp-config").unwrap()).unwrap();
    assert!(mcp.contains("Bearer t00l-token"));
}

#[test]
fn the_core_prompt_keeps_its_rules() {
    let text = core_prompt(&explorer(), None);
    assert!(text.contains("A cluster write waits for a human"));
    assert!(text.contains("Never write in a clone"));
    assert!(!text.contains("{{"));
    assert!(
        !text.contains("What the team knows"),
        "no shared facts, no word of them"
    );
}

#[test]
fn the_core_prompt_names_where_the_team_s_facts_stand() {
    let dir = Path::new("/data/shared/knowledge");
    let text = core_prompt(&explorer(), Some(dir));
    assert!(text.contains("What the team knows"));
    assert!(text.contains("`/data/shared/knowledge`"), "{text}");
    assert!(!text.contains("{{"));
}

#[tokio::test]
async fn the_agent_is_refused_the_cluster_tools_and_told_to_read_through_groove() {
    let root = tempfile::tempdir().unwrap();
    let hosts = ["gitlab.example.com".to_string()];
    let at = Paths {
        hosts: &hosts,
        ..paths(root.path())
    };
    let launch = Launch::plan(&explorer(), &at, &[], None).await.unwrap();
    let at = launch
        .args
        .iter()
        .position(|one| one == "--disallowedTools");
    let denied = &launch.args[at.expect("the deny flag") + 1..];
    assert_eq!(denied[0], "Bash(kubectl:*)");
    for refused in [
        "helm install",
        "helm upgrade",
        "helm uninstall",
        "helm -",
        "helm secrets",
    ] {
        assert!(denied.contains(&format!("Bash({refused}:*)")), "{refused}");
    }
    assert!(
        denied
            .iter()
            .all(|one| !one.starts_with("Bash(helm template")),
        "helm template renders a chart locally"
    );
    assert!(
        denied.contains(&"Bash(inc:*)".to_string()),
        "nor the incident.io CLI"
    );
    assert!(denied.contains(&"Bash(argocd:*)".to_string()));
    let ends = denied.iter().position(|one| one.starts_with("--"));
    assert!(
        ends.is_some(),
        "an option ends the denied list before any other argument"
    );
    assert!(core_prompt(&explorer(), None).contains("`kube` tool"));
}

#[tokio::test]
async fn a_headless_launch_keeps_its_session_and_speaks_stream_json_with_permissions_on_the_stream()
{
    let root = tempfile::tempdir().unwrap();
    let plan = Launch::plan(&explorer(), &paths(root.path()), &[], None)
        .await
        .unwrap();
    let headless = plan.clone().streamed();
    assert_eq!(&headless.args[..plan.args.len()], &plan.args[..]);
    assert!(headless.args.contains(&"-p".to_string()));
    assert_eq!(
        flag_value(&headless.args, "--input-format"),
        Some("stream-json")
    );
    assert_eq!(
        flag_value(&headless.args, "--output-format"),
        Some("stream-json")
    );
    assert_eq!(
        flag_value(&headless.args, "--permission-prompt-tool"),
        Some("stdio")
    );
}

#[tokio::test]
async fn the_agent_s_commands_run_sandboxed_away_from_cluster_credentials() {
    let root = tempfile::tempdir().unwrap();
    let hosts = ["gitlab.example.com".to_string()];
    let at = Paths {
        hosts: &hosts,
        ..paths(root.path())
    };
    let launch = Launch::plan(&explorer(), &at, &[], None).await.unwrap();
    let file = flag_value(&launch.args, "--settings").expect("a settings file");
    let settings: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let sandbox = &settings["sandbox"];
    assert_eq!(sandbox["enabled"], true);
    assert_eq!(sandbox["allowUnsandboxedCommands"], false);
    assert_eq!(sandbox["failIfUnavailable"], true);
    let kube = root.path().join(".kube").to_string_lossy().into_owned();
    let hidden = sandbox["filesystem"]["denyRead"].as_array().unwrap();
    assert!(hidden.contains(&serde_json::json!(kube)), "{hidden:?}");
    let hosts = sandbox["network"]["allowedDomains"].as_array().unwrap();
    assert!(hosts.contains(&serde_json::json!("github.com")));
    assert!(
        hosts.contains(&serde_json::json!("gitlab.example.com")),
        "the config's own"
    );
}
