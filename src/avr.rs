//! Average-and-range method (AIAG form).

use crate::constants::{lookup, D4, K1, K2, K3, MAX_AVR_PARTS};
use crate::data::{Finding, Study};
use crate::json::{obj, Json};
use crate::pyfmt::fmt_g;
use crate::report::{build, MethodResult, Variances};
use crate::stats::{fmean, max, min, sq};

/// Range (max - min) of each cell, in cell order.
pub fn cell_ranges(study: &Study) -> Vec<f64> {
    study.cells.iter().map(|c| max(&c.values) - min(&c.values)).collect()
}

fn d4(trials: usize) -> f64 {
    lookup(&D4, trials).expect("trials are 2 or 3 after the design check")
}

/// GRR010: one warning per cell range above UCL_R.
pub fn range_findings(study: &Study) -> Vec<Finding> {
    let ranges = cell_ranges(study);
    let ucl = d4(study.trials) * fmean(&ranges);
    let mut out = Vec::new();
    for (cell, &rng) in study.cells.iter().zip(ranges.iter()) {
        if rng > ucl {
            let msg = format!(
                "cell {}/{} range {} is above UCL_R {}",
                study.parts[cell.part],
                study.operators[cell.operator],
                fmt_g(rng, 4),
                fmt_g(ucl, 4)
            );
            out.push(Finding::new("GRR010", "warning", &msg));
        }
    }
    out
}

/// Return (result or None when skipped, findings).
pub fn compute(study: &Study, tolerance: Option<f64>) -> (Option<MethodResult>, Vec<Finding>) {
    let p = study.parts.len();
    let o = study.operators.len();
    let r = study.trials;
    let k3 = match lookup(&K3, p) {
        Some(k) if p <= MAX_AVR_PARTS => k,
        _ => {
            let skip = Finding::new("GRR015", "info", "avr needs 2 to 10 parts; avr skipped");
            return (None, vec![skip]);
        }
    };
    let k1 = lookup(&K1, r).expect("trials are 2 or 3 after the design check");
    let k2 = lookup(&K2, o).expect("operators are 2 or 3 after the design check");
    let mut findings = Vec::new();

    let rbb = fmean(&cell_ranges(study));
    let ev = rbb * k1;
    let op_means: Vec<f64> = (0..o).map(|j| fmean(&study.operator_values(j))).collect();
    let x_diff = max(&op_means) - min(&op_means);
    let term = sq(x_diff * k2) - sq(ev) / (p * r) as f64;
    let av = if term < 0.0 {
        findings.push(Finding::new(
            "GRR014",
            "warning",
            "avr: reproducibility estimate was negative and set to 0",
        ));
        0.0
    } else {
        term.sqrt()
    };
    let grr = ev.hypot(av);
    let part_means: Vec<f64> = (0..p).map(|i| fmean(&study.part_values(i))).collect();
    let rp = max(&part_means) - min(&part_means);
    let pv = rp * k3;
    let tv = grr.hypot(pv);

    let details = obj(vec![
        ("ev", Json::Float(ev)),
        ("av", Json::Float(av)),
        ("grr", Json::Float(grr)),
        ("pv", Json::Float(pv)),
        ("tv", Json::Float(tv)),
        ("r_barbar", Json::Float(rbb)),
        ("x_diff", Json::Float(x_diff)),
        ("rp", Json::Float(rp)),
        ("ucl_r", Json::Float(d4(r) * rbb)),
    ]);
    let var = Variances { rep: sq(ev), av: sq(av), part: sq(pv), op: None, po: None };
    let (res, more) = build("avr", var, tolerance, details);
    findings.extend(more);
    (Some(res), findings)
}
