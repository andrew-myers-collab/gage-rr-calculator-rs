//! Golden tests: the port output must equal the output of the original
//! (saved in golden/<case>/ by tools/make_golden.py).
//! Text output must be equal. In JSON output each line must be equal, or both
//! lines must hold numbers that differ by no more than one unit in the
//! sixth decimal place (a rounding tie that the last float bit can flip).

use gagerr::cli;
use std::fs;
use std::path::Path;

fn read(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text.replace("\r\n", "\n"),
        Err(e) => panic!("cannot read {}: {}", path.display(), e),
    }
}

fn split_value(line: &str) -> (&str, &str) {
    let body = line.trim_end_matches(',');
    match body.rfind(": ") {
        Some(pos) => (&body[..pos], &body[pos + 2..]),
        None => ("", body),
    }
}

fn json_line_matches(want: &str, got: &str) -> bool {
    if want == got {
        return true;
    }
    if want.ends_with(',') != got.ends_with(',') {
        return false;
    }
    let (want_key, want_value) = split_value(want);
    let (got_key, got_value) = split_value(got);
    if want_key != got_key {
        return false;
    }
    match (want_value.trim().parse::<f64>(), got_value.trim().parse::<f64>()) {
        (Ok(a), Ok(b)) => (a - b).abs() <= 1.5e-6,
        _ => false,
    }
}

fn check_case(name: &str) {
    let dir = Path::new("golden").join(name);
    let args: Vec<String> = read(&dir.join("args.txt")).lines().map(|s| s.to_string()).collect();
    let want_out = read(&dir.join("stdout.txt"));
    let want_err = read(&dir.join("stderr.txt"));
    let want_code: i32 = read(&dir.join("exit.txt")).trim().parse().expect("exit code");
    let got = cli::run(&args);
    assert_eq!(got.code, want_code, "exit code of case {}", name);
    assert_eq!(got.stderr.replace("\r\n", "\n"), want_err, "stderr of case {}", name);
    let got_out = got.stdout.replace("\r\n", "\n");
    if name.ends_with("_json") {
        let want_lines: Vec<&str> = want_out.lines().collect();
        let got_lines: Vec<&str> = got_out.lines().collect();
        assert_eq!(got_lines.len(), want_lines.len(), "line count of case {}\n{}", name, got_out);
        for (w, g) in want_lines.iter().zip(got_lines.iter()) {
            assert!(json_line_matches(w, g), "case {}: want {:?}, got {:?}", name, w, g);
        }
    } else {
        assert_eq!(got_out, want_out, "stdout of case {}", name);
    }
}

#[test]
fn golden_has_three_or_more_cases() {
    let count = fs::read_dir("golden")
        .expect("golden folder")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("args.txt").exists())
        .count();
    assert!(count >= 3, "only {} golden cases", count);
}

#[test]
fn json_line_tolerance_is_one_rounding_unit() {
    assert!(json_line_matches("  \"a\": 0.123456,", "  \"a\": 0.123457,"));
    assert!(!json_line_matches("  \"a\": 0.123456,", "  \"a\": 0.123459,"));
    assert!(!json_line_matches("  \"a\": 1,", "  \"b\": 1,"));
}

#[test]
fn golden_all_equal_check_json() {
    check_case("all_equal_check_json");
}

#[test]
fn golden_bad_value_check_json() {
    check_case("bad_value_check_json");
}

#[test]
fn golden_constants() {
    check_case("constants");
}

#[test]
fn golden_dup_trial_check_text() {
    check_case("dup_trial_check_text");
}

#[test]
fn golden_good_check_text() {
    check_case("good_check_text");
}

#[test]
fn golden_good_json() {
    check_case("good_json");
}

#[test]
fn golden_good_text() {
    check_case("good_text");
}

#[test]
fn golden_interaction_json() {
    check_case("interaction_json");
}

#[test]
fn golden_low_ndc_json() {
    check_case("low_ndc_json");
}

#[test]
fn golden_low_ndc_text() {
    check_case("low_ndc_text");
}

#[test]
fn golden_marginal_text() {
    check_case("marginal_text");
}

#[test]
fn golden_marginal_tol2_json() {
    check_case("marginal_tol2_json");
}

#[test]
fn golden_marginal_tol2_text() {
    check_case("marginal_tol2_text");
}

#[test]
fn golden_messy_anova_json() {
    check_case("messy_anova_json");
}

#[test]
fn golden_messy_check_json() {
    check_case("messy_check_json");
}

#[test]
fn golden_missing_col_check_json() {
    check_case("missing_col_check_json");
}

#[test]
fn golden_neg_var_json() {
    check_case("neg_var_json");
}

#[test]
fn golden_neg_var_text() {
    check_case("neg_var_text");
}

#[test]
fn golden_outlier_range_json() {
    check_case("outlier_range_json");
}

#[test]
fn golden_perfect_json() {
    check_case("perfect_json");
}

#[test]
fn golden_perfect_text() {
    check_case("perfect_text");
}

#[test]
fn golden_unbalanced_check_text() {
    check_case("unbalanced_check_text");
}

#[test]
fn golden_unbalanced_json() {
    check_case("unbalanced_json");
}

#[test]
fn golden_unbalanced_text() {
    check_case("unbalanced_text");
}

#[test]
fn golden_wide12_avr_json() {
    check_case("wide12_avr_json");
}

#[test]
fn golden_wide12_json() {
    check_case("wide12_json");
}

#[test]
fn golden_worked_alpha1_json() {
    check_case("worked_alpha1_json");
}

#[test]
fn golden_worked_text() {
    check_case("worked_text");
}

#[test]
fn golden_worked_tol4_json() {
    check_case("worked_tol4_json");
}
