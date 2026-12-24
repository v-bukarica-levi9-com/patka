//! Tests of the setup scripts run against fake tools. This file holds the harness smoke test.

mod common;
use common::{ScriptEnv, Shell, tree_snapshot};

/// Harness: a fake tool answers and logs; both shells run a file from the temp repo.
#[test]
fn harness_fake_tool_logs_calls_and_answers() {
    for shell in [Shell::Dash, Shell::BashPosix] {
        let te = ScriptEnv::new();
        assert!(te.calls().is_empty());
        te.fake_tool("git", &[("describe", "v1\n", 0)], ("", 7));
        te.write_repo_file("scripts/probe.sh", "git describe --tags\nexit 3\n");
        let before = tree_snapshot(&te.repo());
        let out = te.run_script(shell, "probe.sh", &[], None, &[]);
        assert_eq!(String::from_utf8_lossy(&out.stdout), "v1\n", "{shell:?}");
        assert_eq!(out.status.code(), Some(3), "{shell:?}");
        assert_eq!(te.calls(), vec!["git describe --tags".to_string()]);

        te.write_repo_file("new.txt", "hello");
        let after = tree_snapshot(&te.repo());
        assert!(!before.contains_key("new.txt"));
        assert_eq!(after["new.txt"].0, 5);
    }
}
