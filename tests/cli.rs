//! Input and command-line tests: each input error gives its documented exit code.

use gagerr::cli::{self, Output};
use std::fs;

fn run(args: &[&str]) -> Output {
    let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    cli::run(&owned)
}

#[test]
fn missing_file_is_grr001_exit_2() {
    let out = run(&["study", "golden/inputs/no-such-file.csv"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("GRR001 error: file not readable: No such file or directory"));
    assert_eq!(run(&["check", "golden/inputs/no-such-file.csv"]).code, 2);
}

#[test]
fn empty_file_is_grr001_exit_2() {
    let path = std::env::temp_dir().join(format!("gagerr-empty-{}.csv", std::process::id()));
    fs::write(&path, "").expect("write temp file");
    let name = path.to_string_lossy().to_string();
    let out = run(&["study", name.as_str(), "--format", "json"]);
    let _ = fs::remove_file(&path);
    assert_eq!(out.code, 2);
    assert!(out.stdout.contains("no header row found"));
}

#[test]
fn bad_value_is_grr002_exit_2() {
    let out = run(&["study", "golden/inputs/bad_value.csv"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("GRR002 error: line 3: value is not a finite number"));
}

#[test]
fn unknown_option_exit_2() {
    let out = run(&["study", "golden/inputs/good.csv", "--nope", "1"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("unrecognized arguments"));
}

#[test]
fn bad_option_values_exit_2() {
    let good = "golden/inputs/good.csv";
    assert_eq!(run(&["study", good, "--method", "xbar"]).code, 2);
    assert_eq!(run(&["study", good, "--tolerance", "0"]).code, 2);
    assert_eq!(run(&["study", good, "--tolerance", "abc"]).code, 2);
    assert_eq!(run(&["study", good, "--alpha", "1.5"]).code, 2);
    assert_eq!(run(&["study", good, "--format", "xml"]).code, 2);
    assert_eq!(run(&["study", good, "--tolerance"]).code, 2);
}

#[test]
fn missing_command_or_file_exit_2() {
    assert_eq!(run(&[]).code, 2);
    assert_eq!(run(&["plot"]).code, 2);
    assert_eq!(run(&["study"]).code, 2);
    assert_eq!(run(&["check", "a.csv", "b.csv"]).code, 2);
    assert_eq!(run(&["constants", "extra"]).code, 2);
}

#[test]
fn option_forms_are_accepted() {
    let inline = run(&["study", "golden/inputs/marginal.csv", "--format=json", "--tol", "2.0"]);
    assert_eq!(inline.code, 1);
    assert!(inline.stdout.contains("\"pct_tolerance\""));
    let before = run(&["study", "--method", "anova", "golden/inputs/good.csv"]);
    assert_eq!(before.code, 0);
    assert!(!before.stdout.contains("method: avr"));
    assert!(before.stdout.contains("method: anova"));
}

#[test]
fn avr_only_with_many_parts_exit_2() {
    let out = run(&["study", "golden/inputs/wide12.csv", "--method", "avr"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("GRR015"));
    let both = run(&["study", "golden/inputs/wide12.csv"]);
    assert!(both.code == 0 || both.code == 1);
}

#[test]
fn check_exit_codes() {
    assert_eq!(run(&["check", "golden/inputs/good.csv"]).code, 0);
    assert_eq!(run(&["check", "golden/inputs/unbalanced.csv"]).code, 2);
}

#[test]
fn constants_and_help() {
    let out = run(&["constants"]);
    assert_eq!(out.code, 0);
    for text in ["K1", "K2", "K3", "D4", "0.8862", "0.5231", "0.3146", "3.267", "2.574"].iter() {
        assert!(out.stdout.contains(*text), "{}", text);
    }
    assert_eq!(run(&["--help"]).code, 0);
    assert_eq!(run(&["study", "-h"]).code, 0);
}

#[test]
fn demo_exits_0_with_summary() {
    let out = run(&["demo"]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("result: avr acceptable, anova acceptable"));
    assert!(out.stdout.contains("samples/unbalanced.csv"));
    assert!(out.stdout.contains("result: avr not acceptable, anova not acceptable"));
}
