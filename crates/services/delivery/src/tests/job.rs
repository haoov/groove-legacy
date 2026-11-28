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
