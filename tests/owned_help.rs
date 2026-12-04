//! Tests for the owned-tool footer that this maintained fork adds to its primary help.

use predicates::prelude::*;

#[allow(dead_code)] // shared helpers; only `run` is used here
mod integration_util;
use integration_util::run;

const FOOTER: &str = include_str!("../src/owned.footer");

fn stdout_of(args: &[&str]) -> String {
    let output = run().args(args).assert().success().get_output().clone();
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn owned_footer_is_once_at_the_end_of_primary_help() {
    for args in [
        &["mutants", "--help"][..],
        &["mutants", "-h"],
        &["--help"],
        &["-h"],
    ] {
        let text = stdout_of(args);
        assert!(
            text.trim_end().ends_with(FOOTER.trim_end()),
            "{args:?}: footer missing or not last"
        );
        assert_eq!(text.matches(FOOTER.trim_end()).count(), 1, "{args:?}");
        assert_eq!(
            text.matches("Maintained by Joshua Li:").count(),
            1,
            "{args:?}"
        );
    }
}

#[test]
fn owned_footer_names_the_repository_without_a_disabled_issue_tracker() {
    assert!(
        FOOTER.starts_with(
            "Maintained by Joshua Li: https://github.com/laputa-systems/cargo-mutants\n"
        )
    );
    assert!(!FOOTER.contains("issue tracker"));
}

#[test]
fn owned_footer_is_absent_from_other_output() {
    for args in [
        &["mutants", "--version"][..],
        &["mutants", "--completions", "bash"],
        &["mutants", "--completions", "zsh"],
        &["mutants", "--emit-schema=config"],
    ] {
        let text = stdout_of(args);
        assert!(!text.is_empty(), "{args:?}");
        assert!(!text.contains("Maintained by Joshua Li:"), "{args:?}");
    }
    run()
        .args(["mutants", "--version"])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^cargo-mutants \d+\.\d+\.\d+(-.*)?\n$").unwrap());
}
