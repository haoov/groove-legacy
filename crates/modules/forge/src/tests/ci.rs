//! A pipeline's stages and their jobs, on both forges, for the MR tab to fold.

use groove_types::CiState;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn gitlab_reads_each_stage_with_its_jobs_in_the_pipeline_s_order() {
    let mut mr = super::gitlab::mr("opened");
    mr["headPipeline"]["stages"] = json!({ "nodes": [
        { "name": "check", "status": "success", "jobs": { "nodes": [
            { "id": "gid://gitlab/Ci::Build/1", "name": "fmt", "status": "SUCCESS",
              "webPath": "/acme/devops/orchard/-/jobs/1" } ] } },
        { "name": "test", "status": "failed", "jobs": { "nodes": [
            { "id": "gid://gitlab/Ci::Build/2", "name": "test linux", "status": "SUCCESS", "webPath": "/x/-/jobs/2" },
            { "id": "gid://gitlab/Ci::Build/3", "name": "test macos", "status": "FAILED", "webPath": "/x/-/jobs/3" } ] } }
    ] });
    let (_server, gitlab) = super::gitlab::gitlab(super::gitlab::by_branch(vec![mr])).await;
    let read = gitlab
        .find_mr(&super::gitlab::repo(), "b")
        .await
        .unwrap()
        .unwrap();
    let stages = read.ci.expect("its pipeline").stages;
    let named: Vec<(&str, CiState)> = stages
        .iter()
        .map(|one| (one.name.as_str(), one.state))
        .collect();
    assert_eq!(
        named,
        [("check", CiState::Success), ("test", CiState::Failed)]
    );
    let failed = &stages[1].jobs[1];
    assert_eq!(
        (failed.name.as_str(), failed.state),
        ("test macos", CiState::Failed)
    );
    assert_eq!(failed.id, "gid://gitlab/Ci::Build/3");
    assert!(failed.url.ends_with("/x/-/jobs/3"), "{}", failed.url);
}

#[tokio::test]
async fn github_reads_each_workflow_as_a_stage_its_check_runs_as_jobs() {
    let mut pr = super::github::pr();
    let run = |id: i64, name: &str, conclusion: &str, workflow: &str| {
        json!({
            "__typename": "CheckRun", "databaseId": id, "name": name, "status": "COMPLETED",
            "conclusion": conclusion, "detailsUrl": format!("https://github.com/acme/groove/runs/{id}"),
            "completedAt": "2026-09-19T09:40:00Z",
            "checkSuite": { "workflowRun": { "workflow": { "name": workflow } } }
        })
    };
    pr["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["contexts"]["nodes"] = json!([
        run(1, "fmt", "SUCCESS", "ci"),
        run(2, "macos build", "FAILURE", "package"),
        run(3, "test", "SUCCESS", "ci"),
    ]);
    let (_server, github) = super::github::github(super::github::by_branch(vec![pr])).await;
    let read = github
        .find_mr(&super::github::repo(), "b")
        .await
        .unwrap()
        .unwrap();
    let stages = read.ci.expect("its checks").stages;
    let named: Vec<(&str, CiState, usize)> = stages
        .iter()
        .map(|one| (one.name.as_str(), one.state, one.jobs.len()))
        .collect();
    assert_eq!(
        named,
        [("ci", CiState::Success, 2), ("package", CiState::Failed, 1)]
    );
    assert_eq!(
        stages[1].jobs[0].id, "2",
        "the run's own number, for its log"
    );
}

#[tokio::test]
async fn a_job_s_log_is_read_as_text_from_each_forge_s_own_address() {
    let (server, github) = super::github::github(json!({})).await;
    Mock::given(method("GET"))
        .and(path("/api/v3/repos/team/groove/actions/jobs/42/logs"))
        .respond_with(ResponseTemplate::new(200).set_body_string("step one\nerror: boom\n"))
        .mount(&server)
        .await;
    let log = github
        .job_log(&super::github::repo(), "42")
        .await
        .expect("its log");
    assert_eq!(log, "step one\nerror: boom\n");

    let (server, gitlab) = super::gitlab::gitlab(json!({})).await;
    let at = format!(
        "/api/v4/projects/{}/jobs/7/trace",
        format!(
            "{}/{}",
            super::gitlab::repo().group_path,
            super::gitlab::repo().project
        )
        .replace('/', "%2F")
    );
    Mock::given(method("GET"))
        .and(path(at.as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_string("$ cargo test\n"))
        .mount(&server)
        .await;
    let trace = gitlab
        .job_log(&super::gitlab::repo(), "gid://gitlab/Ci::Build/7")
        .await;
    assert_eq!(trace.expect("its trace"), "$ cargo test\n");
}
