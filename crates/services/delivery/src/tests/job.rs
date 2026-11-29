//! A job's log as the MR tab reads it: terminal codes gone, GitHub's times cut to a clock.

use crate::JobLog;

#[test]
fn a_job_s_log_drops_terminal_codes_and_reads_github_s_times_as_a_clock() {
    let mut log = JobLog::asked("7".into(), "test".into());
    log.read(concat!(
        "2026-11-27T11:32:03.7124460Z hdiutil: create failed\n",
        "section_start:1:prepare\r\u{1b}[0K\u{1b}[32;1mPreparing\u{1b}[0;m\n",
        "plain line\n",
    ));
    let text = log.buffer.expect("read").text();
    assert_eq!(
        text,
        "11:32:03.712 hdiutil: create failed\nPreparing\nplain line"
    );
}

#[test]
fn gitlab_s_sections_and_github_s_groups_split_the_log_one_shown_at_a_time() {
    let mut gitlab = JobLog::asked("7".into(), "test".into());
    gitlab.read(concat!(
        "\u{1b}[0Ksection_start:1:prepare_script\r\u{1b}[0KPreparing\n",
        "Running on runner-1\n",
        "\u{1b}[0Ksection_end:1:prepare_script\r\u{1b}[0K\n",
        "\u{1b}[0Ksection_start:2:step_script[collapsed=true]\r\u{1b}[0K$ cargo test\n",
        "error: boom\n",
        "\u{1b}[0Ksection_end:2:step_script\r\u{1b}[0K\n",
    ));
    let named: Vec<&str> = gitlab
        .sections
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(named, ["prepare script", "step script"]);
    gitlab.show(Some(1));
    assert_eq!(
        gitlab.buffer.as_ref().expect("read").text(),
        "$ cargo test\nerror: boom"
    );
    assert_eq!(gitlab.shown, Some(1));

    let mut github = JobLog::asked("9".into(), "build".into());
    github.read(concat!(
        "2026-11-27T11:30:00.1000000Z ##[group]Run actions/checkout@v4\n",
        "2026-11-27T11:30:01.1000000Z Fetching\n",
        "2026-11-27T11:30:02.1000000Z ##[endgroup]\n",
        "2026-11-27T11:30:03.1000000Z ##[group]Run cargo build\n",
        "2026-11-27T11:30:04.1000000Z Compiling\n",
    ));
    let named: Vec<&str> = github
        .sections
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(named, ["Run actions/checkout@v4", "Run cargo build"]);
    github.show(None);
    assert_eq!(
        github.buffer.as_ref().expect("read").text().lines().count(),
        4,
        "all of it"
    );
}
