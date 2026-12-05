//! Rule tests: each rule ID fires on a planted case and stays quiet on a clean one.

use gagerr::data::{self, Finding, Study};
use gagerr::report::{self, Variances};
use gagerr::{anova, avr, cli};

const WORKED: &str = "part,operator,trial,value
P1,A,1,10.0
P1,A,2,10.2
P2,A,1,12.0
P2,A,2,12.2
P1,B,1,10.4
P1,B,2,10.6
P2,B,1,12.4
P2,B,2,12.6
";

fn ids(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.id.clone()).collect()
}

fn study_from(text: &str) -> Study {
    let (study, findings) = data::parse(text);
    match study {
        Some(s) => s,
        None => panic!("no study: {:?}", findings),
    }
}

fn load(path: &str) -> Study {
    let (study, findings) = data::load(path);
    match study {
        Some(s) => s,
        None => panic!("no study in {}: {:?}", path, findings),
    }
}

/// All findings of a default study run (load, range, avr, anova).
fn study_findings(study: &Study) -> Vec<String> {
    let mut all = avr::range_findings(study);
    all.extend(avr::compute(study, None).1);
    all.extend(anova::compute(study, 0.05, None).1);
    ids(&all)
}

fn has(list: &[String], id: &str) -> bool {
    list.iter().any(|x| x == id)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn grr001_missing_column_and_no_header() {
    let (study, findings) = data::parse("part,operator,value\nP1,A,1.0\n");
    assert!(study.is_none());
    assert_eq!(ids(&findings), vec!["GRR001"]);
    assert!(findings[0].message.contains("trial"));
    let (study, findings) = data::parse("");
    assert!(study.is_none());
    assert_eq!(findings[0].message, "no header row found");
}

#[test]
fn grr002_bad_value_and_bad_trial() {
    for bad in ["abc", "nan", "inf"].iter() {
        let (study, findings) = data::parse(&WORKED.replace("10.6", bad));
        assert!(study.is_none());
        assert_eq!(ids(&findings), vec!["GRR002"], "value {}", bad);
    }
    let (_, findings) = data::parse(&WORKED.replace("P1,A,2,10.2", "P1,A,x,10.2"));
    assert_eq!(ids(&findings), vec!["GRR002"]);
    let (_, findings) = data::parse(&WORKED.replace("P1,A,2,10.2", "P1,A,0,10.2"));
    assert_eq!(ids(&findings), vec!["GRR002"]);
}

#[test]
fn grr003_blank_value() {
    let (study, findings) = data::parse(&WORKED.replace("P1,A,2,10.2", "P1,A,2,"));
    assert!(study.is_none());
    assert_eq!(ids(&findings), vec!["GRR003"]);
    assert_eq!(findings[0].message, "line 3: blank value for part P1, operator A, trial 2");
}

#[test]
fn grr003_duplicate_and_missing_trial() {
    let (study, findings) = data::parse(&WORKED.replace("P1,A,2,10.2", "P1,A,1,10.2"));
    assert!(study.is_none());
    assert!(findings.iter().any(|f| f.message.contains("repeats trial number 1")));
    let short: Vec<&str> = WORKED.trim().lines().collect();
    let text = format!("{}\n", short[..short.len() - 1].join("\n"));
    let (study, findings) = data::parse(&text);
    assert!(study.is_none());
    assert!(has(&ids(&findings), "GRR003"));
}

#[test]
fn grr004_design_size() {
    let one_operator = "part,operator,trial,value\nP1,A,1,10.1\nP1,A,2,10.2\nP2,A,1,11.1\nP2,A,2,11.2\n";
    assert_eq!(ids(&data::parse(one_operator).1), vec!["GRR004"]);
    let one_part = "part,operator,trial,value\nP1,A,1,1\nP1,A,2,2\nP1,B,1,1\nP1,B,2,3\n";
    assert_eq!(ids(&data::parse(one_part).1), vec!["GRR004"]);
    let equal = WORKED
        .lines()
        .enumerate()
        .map(|(i, l)| if i == 0 { l.to_string() } else { format!("{},5.0", &l[..l.rfind(',').unwrap()]) })
        .collect::<Vec<String>>()
        .join("\n");
    let (study, findings) = data::parse(&equal);
    assert!(study.is_none());
    assert_eq!(findings[0].message, "all values are equal; no variation to study");
}

#[test]
fn grr010_fires_on_outlier_cell() {
    let study = load("golden/inputs/outlier_range.csv");
    let found = avr::range_findings(&study);
    assert!(found.iter().any(|f| f.id == "GRR010" && f.message.contains("P07/B")));
}

#[test]
fn grr010_quiet_on_worked_example() {
    assert!(avr::range_findings(&study_from(WORKED)).is_empty());
}

#[test]
fn grr011_fires_when_ndc_below_5() {
    let low = Variances { rep: 1.0, av: 0.0, part: 1.0, op: None, po: None };
    let (res, findings) = report::build("t", low, None, gagerr::json::Json::Null);
    assert_eq!(res.ndc, Some(1));
    assert_eq!(ids(&findings), vec!["GRR011"]);
    let high = Variances { rep: 0.01, av: 0.0, part: 1.0, op: None, po: None };
    let (res, findings) = report::build("t", high, None, gagerr::json::Json::Null);
    assert_eq!(res.ndc, Some(14));
    assert!(findings.is_empty());
}

#[test]
fn grr012_small_study_info() {
    assert!(has(&ids(&data::parse(WORKED).1), "GRR012"));
    assert!(!has(&ids(&data::load("golden/inputs/good.csv").1), "GRR012"));
}

#[test]
fn grr013_pooled_or_not() {
    let (res, findings) = anova::compute(&study_from(WORKED), 0.05, None);
    assert!(has(&ids(&findings), "GRR013"));
    assert_eq!(res.details.get("pooled"), Some(&gagerr::json::Json::Bool(true)));
    let (res, findings) = anova::compute(&load("golden/inputs/interaction.csv"), 0.05, None);
    assert!(!has(&ids(&findings), "GRR013"));
    let p = res.details.get("p_po").and_then(|v| v.as_f64()).unwrap();
    assert!(p < 0.05);
}

#[test]
fn grr014_negative_estimates() {
    let found = study_findings(&load("golden/inputs/neg_var.csv"));
    assert_eq!(found.iter().filter(|x| *x == "GRR014").count(), 2);
    assert!(!has(&study_findings(&load("golden/inputs/good.csv")), "GRR014"));
}

#[test]
fn grr015_avr_skipped_above_10_parts() {
    let (res, findings) = avr::compute(&load("golden/inputs/wide12.csv"), None);
    assert!(res.is_none());
    assert_eq!(ids(&findings), vec!["GRR015"]);
    let (res, _) = avr::compute(&load("golden/inputs/good.csv"), None);
    assert!(res.is_some());
}

#[test]
fn result_bands() {
    assert_eq!(report::classify(9.99, Some(10)), "acceptable");
    assert_eq!(report::classify(10.0, Some(10)), "marginal");
    assert_eq!(report::classify(30.0, Some(10)), "marginal");
    assert_eq!(report::classify(30.01, Some(10)), "not acceptable");
}

#[test]
fn low_ndc_lowers_acceptable() {
    assert_eq!(report::classify(5.0, Some(4)), "marginal");
    assert_eq!(report::classify(5.0, Some(5)), "acceptable");
    assert_eq!(report::classify(5.0, None), "acceptable");
    assert_eq!(report::classify(40.0, Some(2)), "not acceptable");
}

#[test]
fn infinite_ndc_is_json_null() {
    let zero = Variances { rep: 0.0, av: 0.0, part: 1.0, op: None, po: None };
    let (res, _) = report::build("t", zero, None, gagerr::json::Json::Null);
    assert_eq!(res.ndc, None);
    assert!(gagerr::json::dump(&res.to_json()).contains("\"ndc\": null"));
}

#[test]
fn worked_example_avr() {
    let (res, _) = avr::compute(&study_from(WORKED), Some(4.0));
    let res = res.expect("avr runs");
    let d = |k: &str| res.details.get(k).and_then(|v| v.as_f64()).unwrap();
    assert!(close(d("ev"), 0.17724, 1e-5));
    assert!(close(d("av"), 0.26860, 1e-5));
    assert!(close(d("grr"), 0.32181, 1e-5));
    assert!(close(d("pv"), 1.41420, 1e-5));
    assert!(close(d("tv"), 1.45035, 1e-5));
    let grr = res.component("grr").unwrap();
    assert!(close(grr.pct_study_var, 22.19, 0.005));
    assert!(close(grr.pct_tolerance.unwrap(), 48.27, 0.005));
    assert_eq!(res.ndc, Some(6));
}

#[test]
fn worked_example_anova() {
    let (res, _) = anova::compute(&study_from(WORKED), 0.05, None);
    let ss = res.details.get("ss").unwrap();
    let s = |k: &str| ss.get(k).and_then(|v| v.as_f64()).unwrap();
    assert!(close(s("part"), 8.0, 1e-9));
    assert!(close(s("operator"), 0.32, 1e-9));
    assert!(close(s("part_operator"), 0.0, 1e-9));
    assert!(close(s("error"), 0.08, 1e-9));
    assert!(close(res.component("op").unwrap().variance, 0.076, 1e-9));
    assert!(close(res.component("part").unwrap().variance, 1.996, 1e-9));
    assert!(close(res.component("grr").unwrap().variance, 0.092, 1e-9));
    assert!(close(res.component("rep").unwrap().variance, 0.016, 1e-9));
    assert!(close(res.grr_pct, 20.99, 0.005));
    assert_eq!(res.ndc, Some(6));
}

#[test]
fn tolerance_uses_larger_percent() {
    let study = load("golden/inputs/good.csv");
    let (plain, _) = anova::compute(&study, 0.05, None);
    assert_eq!(plain.result, "acceptable");
    let (tol, _) = anova::compute(&study, 0.05, Some(0.5));
    let grr = tol.component("grr").unwrap();
    assert!(grr.pct_tolerance.unwrap() > grr.pct_study_var);
    assert_eq!(tol.grr_pct, grr.pct_tolerance.unwrap());
    assert_ne!(tol.result, "acceptable");
}

#[test]
fn column_order_and_extra_columns_are_free() {
    let swapped: Vec<String> = WORKED
        .trim()
        .lines()
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            format!("x,{},{},{},{}", f[3], f[2], f[1], f[0])
        })
        .collect();
    let text = format!("{}\n", swapped.join("\n"));
    assert_eq!(study_from(&text).cells, study_from(WORKED).cells);
}

#[test]
fn sample_files_give_expected_exit_codes() {
    let expected = [
        ("samples/good.csv", 0),
        ("samples/marginal.csv", 1),
        ("samples/interaction.csv", 1),
        ("samples/outlier_range.csv", 0),
        ("samples/unbalanced.csv", 2),
        ("samples/worked.csv", 1),
    ];
    for &(path, code) in expected.iter() {
        let args = vec!["study".to_string(), path.to_string()];
        assert_eq!(cli::run(&args).code, code, "{}", path);
    }
}
