//! Build method results, classify them, and write text and JSON reports.

use crate::constants::NDC_FACTOR;
use crate::data::{Finding, Study};
use crate::json::{dump, obj, Json};
use crate::pyfmt::fmt_g;

/// Report rows: component key and label, in print order.
const ROWS: [(&str, &str); 7] = [
    ("rep", "Repeatability (EV)"),
    ("av", "Reproducibility (AV)"),
    ("op", "Operator"),
    ("po", "Part x Operator"),
    ("grr", "GRR"),
    ("part", "Part (PV)"),
    ("tot", "Total"),
];

/// One variance component with its percentages.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub key: String,
    pub variance: f64,
    pub std_dev: f64,
    pub pct_contribution: f64,
    pub pct_study_var: f64,
    pub pct_tolerance: Option<f64>,
}

/// The result of one method (avr or anova).
#[derive(Debug, Clone, PartialEq)]
pub struct MethodResult {
    pub method: String,
    pub components: Vec<Component>,
    /// None means infinite (sigma GRR is 0).
    pub ndc: Option<i64>,
    pub grr_pct: f64,
    pub result: String,
    pub details: Json,
}

impl MethodResult {
    pub fn component(&self, key: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.key == key)
    }

    pub fn to_json(&self) -> Json {
        let comps: Vec<(String, Json)> = self
            .components
            .iter()
            .map(|c| {
                let mut fields = vec![
                    ("variance", Json::Float(c.variance)),
                    ("std_dev", Json::Float(c.std_dev)),
                    ("pct_contribution", Json::Float(c.pct_contribution)),
                    ("pct_study_var", Json::Float(c.pct_study_var)),
                ];
                if let Some(t) = c.pct_tolerance {
                    fields.push(("pct_tolerance", Json::Float(t)));
                }
                (c.key.clone(), obj(fields))
            })
            .collect();
        let ndc = match self.ndc {
            Some(n) => Json::Int(n),
            None => Json::Null,
        };
        obj(vec![
            ("method", Json::Str(self.method.clone())),
            ("components", Json::Obj(comps)),
            ("ndc", ndc),
            ("grr_pct", Json::Float(self.grr_pct)),
            ("result", Json::Str(self.result.clone())),
            ("details", self.details.clone()),
        ])
    }
}

/// Result band for a %GRR and an ndc (None = infinite).
pub fn classify(pct: f64, ndc: Option<i64>) -> &'static str {
    let band = if pct < 10.0 {
        "acceptable"
    } else if pct <= 30.0 {
        "marginal"
    } else {
        "not acceptable"
    };
    match ndc {
        Some(n) if band == "acceptable" && n < 5 => "marginal",
        _ => band,
    }
}

fn pct(num: f64, den: f64) -> f64 {
    if den > 0.0 {
        100.0 * num / den
    } else {
        0.0
    }
}

/// Variance components that go into one method result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Variances {
    pub rep: f64,
    pub av: f64,
    pub part: f64,
    /// Operator and part x operator terms: ANOVA only.
    pub op: Option<f64>,
    pub po: Option<f64>,
}

/// Build one method result from variance components. Return (result, findings).
pub fn build(
    method: &str,
    var: Variances,
    tolerance: Option<f64>,
    details: Json,
) -> (MethodResult, Vec<Finding>) {
    let var_grr = var.rep + var.av;
    let var_tot = var_grr + var.part;
    let sd_tot = var_tot.sqrt();
    let rows: [(&str, Option<f64>); 7] = [
        ("rep", Some(var.rep)),
        ("av", Some(var.av)),
        ("op", var.op),
        ("po", var.po),
        ("grr", Some(var_grr)),
        ("part", Some(var.part)),
        ("tot", Some(var_tot)),
    ];
    let mut components: Vec<Component> = Vec::new();
    for &(key, value) in rows.iter() {
        let v = match value {
            Some(v) => v,
            None => continue,
        };
        let sigma = v.sqrt();
        components.push(Component {
            key: key.to_string(),
            variance: v,
            std_dev: sigma,
            pct_contribution: pct(v, var_tot),
            pct_study_var: pct(sigma, sd_tot),
            pct_tolerance: tolerance.map(|t| 100.0 * 6.0 * sigma / t),
        });
    }
    let sigma_grr = var_grr.sqrt();
    let sigma_part = var.part.sqrt();
    let ndc = if sigma_grr == 0.0 {
        None
    } else {
        let n = (NDC_FACTOR * sigma_part / sigma_grr).floor() as i64;
        Some(if n < 1 { 1 } else { n })
    };
    let grr_pct = {
        let grr = components.iter().find(|c| c.key == "grr");
        let study_var = grr.map(|c| c.pct_study_var).unwrap_or(0.0);
        match grr.and_then(|c| c.pct_tolerance) {
            Some(t) => study_var.max(t),
            None => study_var,
        }
    };
    let mut findings = Vec::new();
    if let Some(n) = ndc {
        if n < 5 {
            let msg = format!("{}: ndc {} is below 5", method, n);
            findings.push(Finding::new("GRR011", "warning", &msg));
        }
    }
    let result = MethodResult {
        method: method.to_string(),
        components,
        ndc,
        grr_pct,
        result: classify(grr_pct, ndc).to_string(),
        details,
    };
    (result, findings)
}

fn ndc_text(ndc: Option<i64>) -> String {
    match ndc {
        Some(n) => n.to_string(),
        None => "inf".to_string(),
    }
}

/// Text table of one method result.
pub fn text_method(res: &MethodResult) -> String {
    let tol = res.component("grr").map_or(false, |c| c.pct_tolerance.is_some());
    let mut head = format!(
        "{:<22}{:>12}{:>12}{:>15}{:>12}",
        "source", "variance", "std_dev", "%contribution", "%study_var"
    );
    if tol {
        head.push_str(&format!("{:>12}", "%tolerance"));
    }
    let mut lines = vec![format!("method: {}", res.method), head];
    for &(key, label) in ROWS.iter() {
        let c = match res.component(key) {
            Some(c) => c,
            None => continue,
        };
        let mut line = format!(
            "{:<22}{:>12}{:>12}{:>15.1}{:>12.1}",
            label,
            fmt_g(c.variance, 4),
            fmt_g(c.std_dev, 4),
            c.pct_contribution,
            c.pct_study_var
        );
        if tol {
            line.push_str(&format!("{:>12.1}", c.pct_tolerance.unwrap_or(0.0)));
        }
        lines.push(line);
    }
    lines.push(format!("ndc: {}", ndc_text(res.ndc)));
    lines.push(format!(
        "result: {} (%GRR {:.1} %; ndc {})",
        res.result,
        res.grr_pct,
        ndc_text(res.ndc)
    ));
    lines.join("\n")
}

/// Text list of findings.
pub fn text_findings(findings: &[Finding]) -> String {
    if findings.is_empty() {
        return "findings: none".to_string();
    }
    let mut lines = vec!["findings:".to_string()];
    for f in findings {
        lines.push(format!("  {} {}: {}", f.id, f.severity, f.message));
    }
    lines.join("\n")
}

/// Text report of a study.
pub fn text_study(
    name: &str,
    study: &Study,
    results: &[MethodResult],
    findings: &[Finding],
    tolerance: Option<f64>,
) -> String {
    let p = study.parts.len();
    let o = study.operators.len();
    let r = study.trials;
    let mut lines = vec![
        format!("file: {}", name),
        format!("design: {} parts x {} operators x {} trials ({} readings)", p, o, r, p * o * r),
    ];
    if let Some(t) = tolerance {
        lines.push(format!("tolerance: {}", fmt_g(t, 6)));
    }
    for res in results {
        lines.push(String::new());
        lines.push(text_method(res));
    }
    lines.push(String::new());
    lines.push(text_findings(findings));
    lines.push(String::new());
    let summary: Vec<String> = results.iter().map(|r| format!("{} {}", r.method, r.result)).collect();
    lines.push(format!("result: {}", summary.join(", ")));
    lines.join("\n")
}

fn findings_json(findings: &[Finding]) -> Json {
    Json::Arr(findings.iter().map(|f| f.to_json()).collect())
}

/// JSON report of a study.
pub fn json_study(name: &str, study: &Study, results: &[MethodResult], findings: &[Finding]) -> String {
    let methods: Vec<(String, Json)> = results.iter().map(|r| (r.method.clone(), r.to_json())).collect();
    dump(&obj(vec![
        ("file", Json::Str(name.to_string())),
        (
            "design",
            obj(vec![
                ("parts", Json::Int(study.parts.len() as i64)),
                ("operators", Json::Int(study.operators.len() as i64)),
                ("trials", Json::Int(study.trials as i64)),
            ]),
        ),
        ("methods", Json::Obj(methods)),
        ("findings", findings_json(findings)),
    ]))
}

/// JSON report when no method can run (input errors).
pub fn json_failure(name: &str, findings: &[Finding]) -> String {
    dump(&obj(vec![
        ("file", Json::Str(name.to_string())),
        ("design", Json::Obj(Vec::new())),
        ("methods", Json::Obj(Vec::new())),
        ("findings", findings_json(findings)),
    ]))
}

/// Text report of the check command.
pub fn text_check(name: &str, study: Option<&Study>, findings: &[Finding]) -> String {
    let mut lines = vec![format!("file: {}", name)];
    if let Some(s) = study {
        lines.push(format!(
            "design: {} parts, {} operators, {} trials, {} cells",
            s.parts.len(),
            s.operators.len(),
            s.trials,
            s.cells.len()
        ));
    }
    lines.push(text_findings(findings));
    lines.join("\n")
}

/// JSON report of the check command.
pub fn json_check(name: &str, study: Option<&Study>, findings: &[Finding]) -> String {
    let design = match study {
        Some(s) => obj(vec![
            ("parts", Json::Int(s.parts.len() as i64)),
            ("operators", Json::Int(s.operators.len() as i64)),
            ("trials", Json::Int(s.trials as i64)),
            ("cells", Json::Int(s.cells.len() as i64)),
        ]),
        None => Json::Obj(Vec::new()),
    };
    dump(&obj(vec![
        ("file", Json::Str(name.to_string())),
        ("design", design),
        ("findings", findings_json(findings)),
    ]))
}
