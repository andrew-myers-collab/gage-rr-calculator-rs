//! Command line: study, check, constants, and demo.
//!
//! `run` returns the exit code and the text for stdout and stderr, so the
//! tests can call it without a child process.

use crate::anova;
use crate::avr;
use crate::constants;
use crate::data::{self, Finding, Study};
use crate::report::{self, MethodResult};

/// Exit code and output text of one command.
#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Method {
    Avr,
    Anova,
    Both,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudyOptions {
    pub method: Method,
    pub tolerance: Option<f64>,
    pub alpha: f64,
    pub json: bool,
}

impl Default for StudyOptions {
    fn default() -> StudyOptions {
        StudyOptions { method: Method::Both, tolerance: None, alpha: 0.05, json: false }
    }
}

enum Command {
    Help,
    Study(String, StudyOptions),
    Check(String, bool),
    Constants,
    Demo,
}

const USAGE: &str = "usage: grr [-h] {study,check,constants,demo} ...";

const HELP: &str = "usage: grr [-h] {study,check,constants,demo} ...

Gage R&R calculator

commands:
  study FILE.csv [--method avr|anova|both] [--tolerance T] [--alpha A] [--format text|json]
                 calculate a study
  check FILE.csv [--format text|json]
                 check the design of a data file
  constants      print the K1, K2, K3 and D4 table
  demo           run the study command on the sample files";

/// Run one command line (without the program name).
pub fn run(args: &[String]) -> Output {
    match parse_args(args) {
        Err(msg) => Output {
            code: 2,
            stdout: String::new(),
            stderr: format!("{}\ngrr: error: {}\n", USAGE, msg),
        },
        Ok(Command::Help) => text_output(0, format!("{}\n", HELP)),
        Ok(Command::Study(file, opts)) => study(&file, data::load(&file), &opts),
        Ok(Command::Check(file, json)) => check(&file, data::load(&file), json),
        Ok(Command::Constants) => text_output(0, format!("{}\n", constants::table_text())),
        Ok(Command::Demo) => demo(),
    }
}

fn text_output(code: i32, stdout: String) -> Output {
    Output { code, stdout, stderr: String::new() }
}

/// Print input errors and return exit code 2.
fn fail(name: &str, findings: &[Finding], json: bool) -> Output {
    if json {
        text_output(2, format!("{}\n", report::json_failure(name, findings)))
    } else {
        Output {
            code: 2,
            stdout: String::new(),
            stderr: format!("{}\n", report::text_findings(findings)),
        }
    }
}

/// The study command on a loaded file.
pub fn study(name: &str, loaded: (Option<Study>, Vec<Finding>), opts: &StudyOptions) -> Output {
    let (found, mut findings) = loaded;
    let study = match found {
        Some(s) => s,
        None => return fail(name, &findings, opts.json),
    };
    findings.extend(avr::range_findings(&study));
    let mut results: Vec<MethodResult> = Vec::new();
    if opts.method != Method::Anova {
        let (res, more) = avr::compute(&study, opts.tolerance);
        findings.extend(more);
        if let Some(r) = res {
            results.push(r);
        }
    }
    if opts.method != Method::Avr {
        let (res, more) = anova::compute(&study, opts.alpha, opts.tolerance);
        findings.extend(more);
        results.push(res);
    }
    if results.is_empty() {
        return fail(name, &findings, opts.json);
    }
    let text = if opts.json {
        report::json_study(name, &study, &results, &findings)
    } else {
        report::text_study(name, &study, &results, &findings, opts.tolerance)
    };
    let code = if results.iter().all(|r| r.result == "acceptable") { 0 } else { 1 };
    text_output(code, format!("{}\n", text))
}

/// The check command on a loaded file.
pub fn check(name: &str, loaded: (Option<Study>, Vec<Finding>), json: bool) -> Output {
    let (found, mut findings) = loaded;
    if let Some(s) = &found {
        findings.extend(avr::range_findings(s));
    }
    let text = if json {
        report::json_check(name, found.as_ref(), &findings)
    } else {
        report::text_check(name, found.as_ref(), &findings)
    };
    let code = if found.is_some() { 0 } else { 2 };
    text_output(code, format!("{}\n", text))
}

const SAMPLES: [(&str, &str); 6] = [
    ("samples/good.csv", include_str!("../samples/good.csv")),
    ("samples/marginal.csv", include_str!("../samples/marginal.csv")),
    ("samples/interaction.csv", include_str!("../samples/interaction.csv")),
    ("samples/outlier_range.csv", include_str!("../samples/outlier_range.csv")),
    ("samples/unbalanced.csv", include_str!("../samples/unbalanced.csv")),
    ("samples/worked.csv", include_str!("../samples/worked.csv")),
];

fn last_line(out: &Output) -> String {
    let text = if out.stdout.trim().is_empty() { &out.stderr } else { &out.stdout };
    text.trim_end().lines().last().unwrap_or("").trim().to_string()
}

/// Run the study command on the sample files (built into the program).
fn demo() -> Output {
    let mut text = String::new();
    text.push_str("demo: grr study samples/good.csv\n\n");
    let good = study(SAMPLES[0].0, data::parse(SAMPLES[0].1), &StudyOptions::default());
    text.push_str(&good.stdout);
    text.push_str("\nsummary: grr study on each sample file (exit code, last line)\n");
    for &(name, csv_text) in SAMPLES.iter() {
        let out = study(name, data::parse(csv_text), &StudyOptions::default());
        text.push_str(&format!("  {:<38} exit {}  {}\n", name, out.code, last_line(&out)));
    }
    let tight = StudyOptions { tolerance: Some(2.0), ..StudyOptions::default() };
    let out = study(SAMPLES[1].0, data::parse(SAMPLES[1].1), &tight);
    let label = format!("{} --tolerance 2", SAMPLES[1].0);
    text.push_str(&format!("  {:<38} exit {}  {}\n", label, out.code, last_line(&out)));
    text_output(0, text)
}

// ---- argument parsing ----

struct Parsed {
    positionals: Vec<String>,
    options: Vec<(String, String)>,
    help: bool,
}

/// A negative number such as -1 or -.5 is a value, not an option.
fn is_negative_number(arg: &str) -> bool {
    let rest = match arg.strip_prefix('-') {
        Some(r) => r,
        None => return false,
    };
    !rest.is_empty()
        && rest.chars().all(|c| c.is_ascii_digit() || c == '.')
        && rest.chars().any(|c| c.is_ascii_digit())
}

fn looks_like_option(arg: &str) -> bool {
    arg.starts_with('-') && arg.len() > 1 && !is_negative_number(arg)
}

/// Find the option name; a unique prefix such as --tol is accepted.
fn resolve(given: &str, names: &[&str]) -> Result<String, String> {
    if names.iter().any(|n| *n == given) {
        return Ok(given.to_string());
    }
    let matches: Vec<&str> = if given.starts_with("--") {
        names.iter().filter(|n| n.starts_with(given)).cloned().collect()
    } else {
        Vec::new()
    };
    match matches.len() {
        1 => Ok(matches[0].to_string()),
        0 => Err(format!("unrecognized arguments: {}", given)),
        _ => Err(format!("ambiguous option: {} could match {}", given, matches.join(", "))),
    }
}

fn split_options(args: &[String], names: &[&str]) -> Result<Parsed, String> {
    let mut out = Parsed { positionals: Vec::new(), options: Vec::new(), help: false };
    let mut only_positionals = false;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].clone();
        i += 1;
        if !only_positionals && arg == "--" {
            only_positionals = true;
            continue;
        }
        if only_positionals || !looks_like_option(&arg) {
            out.positionals.push(arg);
            continue;
        }
        if arg == "-h" {
            out.help = true;
            continue;
        }
        let (given, inline) = match arg.find('=') {
            Some(pos) => (arg[..pos].to_string(), Some(arg[pos + 1..].to_string())),
            None => (arg.clone(), None),
        };
        let name = resolve(&given, names)?;
        if name == "--help" {
            out.help = true;
            continue;
        }
        let value = match inline {
            Some(v) => v,
            None => {
                if i < args.len() && !looks_like_option(&args[i]) {
                    i += 1;
                    args[i - 1].clone()
                } else {
                    return Err(format!("argument {}: expected one argument", name));
                }
            }
        };
        out.options.push((name, value));
    }
    Ok(out)
}

fn one_file(positionals: &[String]) -> Result<String, String> {
    match positionals.len() {
        0 => Err("the following arguments are required: file".to_string()),
        1 => Ok(positionals[0].clone()),
        _ => Err(format!("unrecognized arguments: {}", positionals[1..].join(" "))),
    }
}

fn parse_float(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok()
}

fn parse_tolerance(text: &str) -> Result<f64, String> {
    match parse_float(text) {
        Some(v) if v > 0.0 => Ok(v),
        Some(_) => Err("argument --tolerance: tolerance must be greater than 0".to_string()),
        None => Err(format!("argument --tolerance: invalid value: '{}'", text)),
    }
}

fn parse_alpha(text: &str) -> Result<f64, String> {
    match parse_float(text) {
        Some(v) if (0.0..=1.0).contains(&v) => Ok(v),
        Some(_) => Err("argument --alpha: alpha must be between 0 and 1".to_string()),
        None => Err(format!("argument --alpha: invalid value: '{}'", text)),
    }
}

fn parse_format(text: &str) -> Result<bool, String> {
    match text {
        "text" => Ok(false),
        "json" => Ok(true),
        _ => Err(format!(
            "argument --format: invalid choice: '{}' (choose from 'text', 'json')",
            text
        )),
    }
}

fn parse_method(text: &str) -> Result<Method, String> {
    match text {
        "avr" => Ok(Method::Avr),
        "anova" => Ok(Method::Anova),
        "both" => Ok(Method::Both),
        _ => Err(format!(
            "argument --method: invalid choice: '{}' (choose from 'avr', 'anova', 'both')",
            text
        )),
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let first = match args.first() {
        Some(a) => a.as_str(),
        None => return Err("the following arguments are required: command".to_string()),
    };
    let rest = &args[1..];
    match first {
        "-h" | "--help" => Ok(Command::Help),
        "study" => {
            let names = ["--method", "--tolerance", "--alpha", "--format", "--help"];
            let parsed = split_options(rest, &names)?;
            if parsed.help {
                return Ok(Command::Help);
            }
            let mut opts = StudyOptions::default();
            for (name, value) in parsed.options.iter() {
                match name.as_str() {
                    "--method" => opts.method = parse_method(value)?,
                    "--tolerance" => opts.tolerance = Some(parse_tolerance(value)?),
                    "--alpha" => opts.alpha = parse_alpha(value)?,
                    _ => opts.json = parse_format(value)?,
                }
            }
            Ok(Command::Study(one_file(&parsed.positionals)?, opts))
        }
        "check" => {
            let parsed = split_options(rest, &["--format", "--help"])?;
            if parsed.help {
                return Ok(Command::Help);
            }
            let mut json = false;
            for (_, value) in parsed.options.iter() {
                json = parse_format(value)?;
            }
            Ok(Command::Check(one_file(&parsed.positionals)?, json))
        }
        "constants" | "demo" => {
            let parsed = split_options(rest, &["--help"])?;
            if parsed.help {
                return Ok(Command::Help);
            }
            if !parsed.positionals.is_empty() {
                return Err(format!("unrecognized arguments: {}", parsed.positionals.join(" ")));
            }
            if first == "demo" {
                Ok(Command::Demo)
            } else {
                Ok(Command::Constants)
            }
        }
        other => Err(format!(
            "argument command: invalid choice: '{}' (choose from 'study', 'check', 'constants', 'demo')",
            other
        )),
    }
}
