//! Read a crossed study CSV file and check the design.

use std::collections::HashMap;

use crate::csv;
use crate::json::{obj, Json};

pub const MAX_PARTS: usize = 30;
const REQUIRED: [&str; 4] = ["part", "operator", "trial", "value"];

/// One finding: a rule ID, a severity (error, warning, info), and a message.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub id: String,
    pub severity: String,
    pub message: String,
}

impl Finding {
    pub fn new(id: &str, severity: &str, message: &str) -> Finding {
        Finding {
            id: id.to_string(),
            severity: severity.to_string(),
            message: message.to_string(),
        }
    }

    pub fn error(id: &str, message: &str) -> Finding {
        Finding::new(id, "error", message)
    }

    pub fn to_json(&self) -> Json {
        obj(vec![
            ("id", Json::Str(self.id.clone())),
            ("severity", Json::Str(self.severity.clone())),
            ("message", Json::Str(self.message.clone())),
        ])
    }
}

/// The readings of one part x operator cell, ordered by trial number.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub part: usize,
    pub operator: usize,
    pub values: Vec<f64>,
}

/// A balanced, crossed study. Cells keep the order of their first row in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Study {
    pub parts: Vec<String>,
    pub operators: Vec<String>,
    pub trials: usize,
    pub cells: Vec<Cell>,
}

impl Study {
    /// All readings, cell by cell.
    pub fn all_values(&self) -> Vec<f64> {
        self.cells.iter().flat_map(|c| c.values.iter().cloned()).collect()
    }

    /// All readings of one part.
    pub fn part_values(&self, part: usize) -> Vec<f64> {
        self.cells
            .iter()
            .filter(|c| c.part == part)
            .flat_map(|c| c.values.iter().cloned())
            .collect()
    }

    /// All readings of one operator.
    pub fn operator_values(&self, operator: usize) -> Vec<f64> {
        self.cells
            .iter()
            .filter(|c| c.operator == operator)
            .flat_map(|c| c.values.iter().cloned())
            .collect()
    }
}

/// Readings of one cell while the file is read: (trial, value or blank).
struct RawCell {
    part: usize,
    operator: usize,
    readings: Vec<(i64, Option<f64>)>,
}

fn io_reason(err: &std::io::Error) -> String {
    match err.kind() {
        std::io::ErrorKind::NotFound => "No such file or directory".to_string(),
        std::io::ErrorKind::PermissionDenied => "Permission denied".to_string(),
        _ => {
            let text = err.to_string();
            match text.find(" (os error") {
                Some(pos) => text[..pos].to_string(),
                None => text,
            }
        }
    }
}

/// Read a file. Return (study or None, findings).
pub fn load(path: &str) -> (Option<Study>, Vec<Finding>) {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            let msg = format!("file not readable: {}", io_reason(&e));
            return (None, vec![Finding::error("GRR001", &msg)]);
        }
    };
    let text = match String::from_utf8(bytes) {
        Ok(t) => t,
        Err(_) => {
            return (None, vec![Finding::error("GRR001", "file not readable: UnicodeDecodeError")]);
        }
    };
    let body = text.strip_prefix('\u{feff}').unwrap_or(text.as_str());
    parse(body)
}

/// Last column with this name (a later duplicate column wins).
fn column(header: &[String], name: &str) -> Option<usize> {
    header.iter().rposition(|h| h == name)
}

fn cell_text(row: &[String], index: usize) -> &str {
    row.get(index).map(|s| s.as_str()).unwrap_or("")
}

fn index_of(list: &mut Vec<String>, name: &str) -> usize {
    let found = list.iter().position(|x| x == name);
    match found {
        Some(i) => i,
        None => {
            list.push(name.to_string());
            list.len() - 1
        }
    }
}

/// The most common value; on a tie, the value seen first.
fn most_common(values: &[usize]) -> usize {
    let mut seen: Vec<(usize, usize)> = Vec::new();
    for &v in values {
        let found = seen.iter().position(|s| s.0 == v);
        match found {
            Some(i) => seen[i].1 += 1,
            None => seen.push((v, 1)),
        }
    }
    let mut best: Option<(usize, usize)> = None;
    for &(v, count) in seen.iter() {
        let better = match best {
            Some(b) => count > b.1,
            None => true,
        };
        if better {
            best = Some((v, count));
        }
    }
    best.map(|b| b.0).unwrap_or(0)
}

/// Trial numbers that occur more than once, sorted.
fn duplicates(trials: &[i64]) -> Vec<i64> {
    let mut sorted = trials.to_vec();
    sorted.sort();
    let mut out: Vec<i64> = Vec::new();
    for i in 1..sorted.len() {
        if sorted[i] == sorted[i - 1] && out.last() != Some(&sorted[i]) {
            out.push(sorted[i]);
        }
    }
    out
}

fn has_id(findings: &[Finding], id: &str) -> bool {
    findings.iter().any(|f| f.id == id)
}

/// Parse CSV text. Return (study or None, findings).
pub fn parse(text: &str) -> (Option<Study>, Vec<Finding>) {
    let records = csv::records(text);
    let header: Vec<String> = match records.first() {
        Some(row) => row.iter().map(|n| n.trim().to_string()).collect(),
        None => Vec::new(),
    };
    if header.is_empty() {
        return (None, vec![Finding::error("GRR001", "no header row found")]);
    }
    let mut missing: Vec<&str> = Vec::new();
    for &name in REQUIRED.iter() {
        if column(&header, name).is_none() {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        let msg = format!("missing column: {}", missing.join(", "));
        return (None, vec![Finding::error("GRR001", &msg)]);
    }
    let col_part = column(&header, "part").unwrap_or(0);
    let col_oper = column(&header, "operator").unwrap_or(0);
    let col_trial = column(&header, "trial").unwrap_or(0);
    let col_value = column(&header, "value").unwrap_or(0);
    // One column per distinct header name, for the blank-row test.
    let key_cols: Vec<usize> = (0..header.len())
        .filter(|&i| column(&header, &header[i]) == Some(i))
        .collect();

    let mut findings: Vec<Finding> = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    let mut operators: Vec<String> = Vec::new();
    let mut raw_cells: Vec<RawCell> = Vec::new();
    let mut cell_index: HashMap<(usize, usize), usize> = HashMap::new();

    // Line numbers count records after the header; blank records do not count.
    let rows: Vec<&Vec<String>> = records.iter().skip(1).filter(|r| !r.is_empty()).collect();
    for (n, row) in rows.iter().enumerate() {
        let line = n + 2;
        if !key_cols.iter().any(|&i| !cell_text(row, i).trim().is_empty()) {
            continue; // skip blank lines
        }
        let part = cell_text(row, col_part).trim().to_string();
        let oper = cell_text(row, col_oper).trim().to_string();
        if part.is_empty() || oper.is_empty() {
            findings.push(Finding::error("GRR002", &format!("line {}: empty part or operator", line)));
            continue;
        }
        let trial = match cell_text(row, col_trial).trim().parse::<i64>() {
            Ok(t) if t >= 1 => t,
            _ => {
                let msg = format!("line {}: trial is not an integer >= 1", line);
                findings.push(Finding::error("GRR002", &msg));
                continue;
            }
        };
        let raw = cell_text(row, col_value).trim();
        let value = if raw.is_empty() {
            None
        } else {
            match raw.parse::<f64>() {
                Ok(v) if v.is_finite() => Some(v),
                _ => {
                    let msg = format!("line {}: value is not a finite number", line);
                    findings.push(Finding::error("GRR002", &msg));
                    continue;
                }
            }
        };
        let pi = index_of(&mut parts, &part);
        let oi = index_of(&mut operators, &oper);
        let existing = cell_index.get(&(pi, oi)).copied();
        let ci = match existing {
            Some(k) => k,
            None => {
                raw_cells.push(RawCell { part: pi, operator: oi, readings: Vec::new() });
                cell_index.insert((pi, oi), raw_cells.len() - 1);
                raw_cells.len() - 1
            }
        };
        raw_cells[ci].readings.push((trial, value));
        if value.is_none() {
            let msg = format!(
                "line {}: blank value for part {}, operator {}, trial {}",
                line, part, oper, trial
            );
            findings.push(Finding::error("GRR003", &msg));
        }
    }
    if has_id(&findings, "GRR002") {
        return (None, findings);
    }

    // Balance check: every part x operator cell needs the same trial count.
    let mut counts: Vec<(usize, usize, usize)> = Vec::new();
    for p in 0..parts.len() {
        for o in 0..operators.len() {
            let n = match cell_index.get(&(p, o)) {
                Some(&k) => raw_cells[k].readings.len(),
                None => 0,
            };
            counts.push((p, o, n));
        }
    }
    let sizes: Vec<usize> = counts.iter().map(|c| c.2).collect();
    let expected = most_common(&sizes);
    for &(p, o, n) in counts.iter() {
        if n == 0 {
            let msg = format!("no readings for part {}, operator {}", parts[p], operators[o]);
            findings.push(Finding::error("GRR003", &msg));
        } else if n != expected {
            let msg = format!(
                "cell {}/{} has {} trials; most cells have {}",
                parts[p], operators[o], n, expected
            );
            findings.push(Finding::error("GRR003", &msg));
        }
        let trials: Vec<i64> = match cell_index.get(&(p, o)) {
            Some(&k) => raw_cells[k].readings.iter().map(|r| r.0).collect(),
            None => Vec::new(),
        };
        let dup = duplicates(&trials);
        if !dup.is_empty() {
            let list: Vec<String> = dup.iter().map(|t| t.to_string()).collect();
            let msg = format!(
                "cell {}/{} repeats trial number {}",
                parts[p],
                operators[o],
                list.join(", ")
            );
            findings.push(Finding::error("GRR003", &msg));
        }
    }
    let balanced = !has_id(&findings, "GRR003");

    // Size checks.
    if parts.len() < 2 {
        findings.push(Finding::error("GRR004", "a study needs at least 2 parts"));
    }
    if parts.len() > MAX_PARTS {
        let msg = format!("a study allows at most {} parts", MAX_PARTS);
        findings.push(Finding::error("GRR004", &msg));
    }
    if operators.len() < 2 || operators.len() > 3 {
        findings.push(Finding::error("GRR004", "a study needs 2 or 3 operators"));
    }
    if balanced && (expected < 2 || expected > 3) {
        findings.push(Finding::error("GRR004", "a study needs 2 or 3 trials"));
    }
    if balanced && findings.is_empty() {
        let every: Vec<f64> = raw_cells
            .iter()
            .flat_map(|c| c.readings.iter().map(|r| r.1.unwrap_or(0.0)))
            .collect();
        if crate::stats::max(&every) == crate::stats::min(&every) {
            findings.push(Finding::error("GRR004", "all values are equal; no variation to study"));
        }
    }
    if findings.iter().any(|f| f.severity == "error") {
        return (None, findings);
    }

    let cells: Vec<Cell> = raw_cells
        .into_iter()
        .map(|mut c| {
            c.readings.sort_by_key(|r| r.0);
            Cell {
                part: c.part,
                operator: c.operator,
                values: c.readings.iter().map(|r| r.1.unwrap_or(0.0)).collect(),
            }
        })
        .collect();
    if parts.len() < 10 || operators.len() < 3 {
        findings.push(Finding::new(
            "GRR012",
            "info",
            "study is smaller than the usual 10 parts x 3 operators x 3 trials",
        ));
    }
    let study = Study { parts, operators, trials: expected, cells };
    (Some(study), findings)
}
