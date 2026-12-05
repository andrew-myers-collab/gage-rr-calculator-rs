//! Two-way crossed ANOVA with interaction (random effects).

use crate::data::{Finding, Study};
use crate::fdist;
use crate::json::{obj, Json};
use crate::pyfmt::fmt_g;
use crate::report::{build, MethodResult, Variances};
use crate::stats::{fmean, neumaier_sum, sq};

/// Return (result, findings).
pub fn compute(study: &Study, alpha: f64, tolerance: Option<f64>) -> (MethodResult, Vec<Finding>) {
    let p = study.parts.len();
    let o = study.operators.len();
    let r = study.trials;
    let all = study.all_values();
    let grand = fmean(&all);
    let pm: Vec<f64> = (0..p).map(|i| fmean(&study.part_values(i))).collect();
    let om: Vec<f64> = (0..o).map(|j| fmean(&study.operator_values(j))).collect();
    let cm: Vec<f64> = study.cells.iter().map(|c| fmean(&c.values)).collect();
    let mut cell_mean = vec![0.0f64; p * o];
    for (c, &m) in study.cells.iter().zip(cm.iter()) {
        cell_mean[c.part * o + c.operator] = m;
    }

    let part_terms: Vec<f64> = pm.iter().map(|&m| sq(m - grand)).collect();
    let op_terms: Vec<f64> = om.iter().map(|&m| sq(m - grand)).collect();
    let mut err_terms: Vec<f64> = Vec::new();
    for (c, &m) in study.cells.iter().zip(cm.iter()) {
        for &v in c.values.iter() {
            err_terms.push(sq(v - m));
        }
    }
    let tot_terms: Vec<f64> = all.iter().map(|&v| sq(v - grand)).collect();
    // Interaction from the cell means: the same value as
    // SS_tot - SS_part - SS_op - SS_err, without the rounding drift.
    let mut po_terms: Vec<f64> = Vec::new();
    for a in 0..p {
        for b in 0..o {
            po_terms.push(sq(cell_mean[a * o + b] - pm[a] - om[b] + grand));
        }
    }
    let ss_part = (o * r) as f64 * neumaier_sum(&part_terms);
    let ss_op = (p * r) as f64 * neumaier_sum(&op_terms);
    let ss_err = neumaier_sum(&err_terms);
    let ss_tot = neumaier_sum(&tot_terms);
    let ss_po = r as f64 * neumaier_sum(&po_terms);

    let df_part = p - 1;
    let df_op = o - 1;
    let df_po = (p - 1) * (o - 1);
    let df_err = p * o * (r - 1);
    let ms_part = ss_part / df_part as f64;
    let ms_op = ss_op / df_op as f64;
    let ms_po = ss_po / df_po as f64;
    let ms_err = ss_err / df_err as f64;

    // Below this level, a sum of squares is rounding error.
    let noise = 1e-12 * ss_tot;
    let (f_po, p_po) = if ms_err <= noise / df_err as f64 {
        if ss_po > noise {
            (f64::INFINITY, 0.0)
        } else {
            (0.0, 1.0)
        }
    } else {
        let f = ms_po / ms_err;
        (f, fdist::sf(f, df_po as f64, df_err as f64))
    };

    let mut findings = Vec::new();
    let pooled = p_po >= alpha;
    // Estimates: (repeatability, part x operator, operator, part).
    let (var_rep, raw_po, raw_op, raw_part) = if pooled {
        let ms_pool = (ss_po + ss_err) / (df_po + df_err) as f64;
        let msg = format!(
            "anova: interaction pooled (p {:.4} >= alpha {})",
            p_po,
            fmt_g(alpha, 6)
        );
        findings.push(Finding::new("GRR013", "info", &msg));
        (
            ms_pool,
            0.0f64,
            (ms_op - ms_pool) / (p * r) as f64,
            (ms_part - ms_pool) / (o * r) as f64,
        )
    } else {
        (
            ms_err,
            (ms_po - ms_err) / r as f64,
            (ms_op - ms_po) / (p * r) as f64,
            (ms_part - ms_po) / (o * r) as f64,
        )
    };

    // A negative estimate is set to 0 (GRR014), in this order.
    let checks = [("operator", raw_op), ("part x operator", raw_po), ("part", raw_part)];
    for &(name, value) in checks.iter() {
        if value < 0.0 {
            let msg = format!("anova: {} variance estimate was negative and set to 0", name);
            findings.push(Finding::new("GRR014", "warning", &msg));
        }
    }
    let var_op = raw_op.max(0.0);
    let var_po = raw_po.max(0.0);
    let var_part = raw_part.max(0.0);

    let f_json = if f_po.is_infinite() { Json::Null } else { Json::Float(f_po) };
    let details = obj(vec![
        ("alpha", Json::Float(alpha)),
        ("pooled", Json::Bool(pooled)),
        ("f_po", f_json),
        ("p_po", Json::Float(p_po)),
        (
            "ss",
            obj(vec![
                ("part", Json::Float(ss_part)),
                ("operator", Json::Float(ss_op)),
                ("part_operator", Json::Float(ss_po)),
                ("error", Json::Float(ss_err)),
                ("total", Json::Float(ss_tot)),
            ]),
        ),
        (
            "df",
            obj(vec![
                ("part", Json::Int(df_part as i64)),
                ("operator", Json::Int(df_op as i64)),
                ("part_operator", Json::Int(df_po as i64)),
                ("error", Json::Int(df_err as i64)),
            ]),
        ),
        (
            "ms",
            obj(vec![
                ("part", Json::Float(ms_part)),
                ("operator", Json::Float(ms_op)),
                ("part_operator", Json::Float(ms_po)),
                ("error", Json::Float(ms_err)),
            ]),
        ),
    ]);
    let var = Variances {
        rep: var_rep,
        av: var_op + var_po,
        part: var_part,
        op: Some(var_op),
        po: Some(var_po),
    };
    let (res, more) = build("anova", var, tolerance, details);
    findings.extend(more);
    (res, findings)
}
