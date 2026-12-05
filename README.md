# gage-rr-calculator-rs

[![ci](https://github.com/andrew-myers-collab/gage-rr-calculator-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/andrew-myers-collab/gage-rr-calculator-rs/actions/workflows/ci.yml)

A Rust port of `gage-rr-calculator` (Python). A gage repeatability and reproducibility (Gage R&R) study is often done in a spreadsheet with copied constants. A wrong constant, a missing trial, or a range outlier then gives a wrong %GRR that nobody sees. This tool reads a crossed study data set (parts x operators x trials), checks the design, calculates the study with the average-and-range method and the ANOVA method, and prints the variance components, %GRR, number of distinct categories (ndc), and a result band: acceptable, marginal, or not acceptable. It has the same rules, rule IDs, rounding, and exit codes as the original, and it gives the same results on the same synthetic data. It uses the Rust standard library only (no crates).

## Quick start

```
cargo run --quiet -- demo
cargo run --quiet -- study samples/good.csv
cargo run --quiet -- study samples/marginal.csv --tolerance 6.0
cargo run --quiet -- study samples/marginal.csv --format json
cargo run --quiet -- check samples/unbalanced.csv
cargo run --quiet -- constants
cargo test
```

Commands (the same as the original):
- `study FILE.csv [--method avr|anova|both] [--tolerance T] [--alpha A] [--format text|json]`. Default method `both`, default alpha 0.05 (interaction test). Exit 0: every method run gives "acceptable". Exit 1: any method gives "marginal" or "not acceptable". Exit 2: input error (GRR001 to GRR004) or a usage error.
- `check FILE.csv [--format text|json]` prints the design and the findings. Exit 0: no error. Exit 2: error.
- `constants` prints the K1, K2, K3, and D4 table.
- `demo` (new in the port) runs `study samples/good.csv`, then prints one summary line per sample file. Exit 0.

Input: CSV, UTF-8, header required, columns in any order: `part` (text), `operator` (text), `trial` (integer >= 1), `value` (number, any unit). Extra columns are ignored. A blank `value` is a missing cell (GRR003). The design must be crossed and balanced: 2 to 30 parts, 2 or 3 operators, 2 or 3 trials, and the same trial count in every part x operator cell.

## Sample output

`cargo run --quiet -- study golden/inputs/marginal.csv --tolerance 2.0` (exit 1). This text is the golden file `golden/marginal_tol2_text/stdout.txt`, made by the original; the port test compares its output with it.

```
file: golden/inputs/marginal.csv
design: 10 parts x 3 operators x 3 trials (90 readings)
tolerance: 2

method: avr
source                    variance     std_dev  %contribution  %study_var  %tolerance
Repeatability (EV)         0.01894      0.1376            1.3        11.2        41.3
Reproducibility (AV)     0.0008859     0.02976            0.1         2.4         8.9
GRR                        0.01983      0.1408            1.3        11.4        42.2
Part (PV)                    1.495       1.223           98.7        99.3       366.8
Total                        1.515       1.231          100.0       100.0       369.2
ndc: 12
result: not acceptable (%GRR 42.2 %; ndc 12)

method: anova
source                    variance     std_dev  %contribution  %study_var  %tolerance
Repeatability (EV)         0.01959        0.14            1.9        13.8        42.0
Reproducibility (AV)     0.0008965     0.02994            0.1         2.9         9.0
Operator                 0.0008965     0.02994            0.1         2.9         9.0
Part x Operator                  0           0            0.0         0.0         0.0
GRR                        0.02049      0.1431            2.0        14.1        42.9
Part (PV)                    1.013       1.007           98.0        99.0       302.0
Total                        1.034       1.017          100.0       100.0       305.0
ndc: 9
result: not acceptable (%GRR 42.9 %; ndc 9)

findings:
  GRR010 warning: cell P06/C range 0.605 is above UCL_R 0.5997
  GRR013 info: anova: interaction pooled (p 0.4088 >= alpha 0.05)

result: avr not acceptable, anova not acceptable
```

JSON output (`--format json`) has the keys `file`, `design`, `methods`, and `findings`. Keys are sorted. Floats are rounded to 6 places.

## Methods

p = parts, o = operators, r = trials. The formulas are the same as in the original. See `src/avr.rs` and `src/anova.rs`.

Average and range (2 to 10 parts): R_barbar = mean of all cell ranges, EV = R_barbar x K1. X_diff = max operator mean - min operator mean, AV = sqrt((X_diff x K2)^2 - EV^2 / (p x r)); a negative term gives AV = 0 (GRR014). GRR = sqrt(EV^2 + AV^2), PV = Rp x K3, TV = sqrt(GRR^2 + PV^2). A cell range above UCL_R = D4 x R_barbar gives GRR010. With more than 10 parts the avr method is skipped (GRR015).

ANOVA (two-way crossed, random effects): sums of squares for part, operator, interaction, and error; F test of the interaction with the regularized incomplete beta (continued fraction, 200 iterations, eps 1e-12). The interaction is pooled when p >= alpha (GRR013). A negative variance component is set to 0 (GRR014).

Both methods: %tolerance = 100 x 6 x sigma / T. ndc = floor(1.41 x sigma_part / sigma_GRR), minimum 1; if sigma_GRR = 0, ndc is "inf" (JSON null).

Result rules: %GRR < 10 acceptable, 10 to 30 marginal, above 30 not acceptable. With `--tolerance`, %GRR is the larger of %study var and %tolerance. ndc < 5 lowers "acceptable" to "marginal".

Constants (typed from the AIAG MSA Reference Manual, 4th Edition, 2010; K1 by trials, K2 by operators, K3 by parts, D4 by trials): K1 0.8862 / 0.5908; K2 0.7071 / 0.5231; K3 0.7071, 0.5231, 0.4467, 0.4030, 0.3742, 0.3534, 0.3375, 0.3249, 0.3146 for 2 to 10 parts; D4 3.267 / 2.574. A joint AIAG and VDA revision was not confirmed as released when the original was written, so check the edition your customer requires.

Findings:

| ID | Severity | Meaning |
|---|---|---|
| GRR001 | error | File not readable, no header, or a required column missing |
| GRR002 | error | A `value` or `trial` does not parse, or a number is not finite |
| GRR003 | error | Not balanced, a blank value, or a duplicate trial number |
| GRR004 | error | Fewer than 2 parts, operators outside 2..3, trials outside 2..3, more than 30 parts, or all values equal |
| GRR010 | warning | A cell range is above UCL_R (one finding per cell) |
| GRR011 | warning | ndc < 5 |
| GRR012 | info | Fewer than 10 parts or fewer than 3 operators |
| GRR013 | info | ANOVA interaction pooled |
| GRR014 | warning | A variance component estimate was negative and set to 0 |
| GRR015 | info | avr skipped (more than 10 parts) |

## Design notes

- `cli::run` takes the arguments and returns the exit code with the stdout and stderr text. `main` only prints. The tests call `run` directly, with no child process.
- Numbers must print the same as in Python. `src/pyfmt.rs` makes the Python `repr` form (shortest round-trip digits, `1e-05` style exponents) and the `g` format from the exact Rust float formats. Rounding to 6 places goes through the exact decimal text, as Python `round` does.
- Sums follow the original at the bit level where it is cheap: means use an exactly rounded sum (as `statistics.fmean`), and other sums use the compensated sum of Python 3.12 and later.
- Rust has no stable log-gamma function. `src/fdist.rs` uses the Stirling series after a shift to x >= 15. Against Python `math.lgamma` the error is below 3e-13 for the half-integer arguments that occur; the F test p-value moves by less than 2e-13.
- The CSV reader is small and written by hand (quotes, doubled quotes, blank lines, CR LF). Line numbers in messages count records, as the Python `csv` module does.
- The JSON writer sorts keys, indents by 2, and escapes non-ASCII text, as Python `json.dumps(..., sort_keys=True, indent=2)` does.
- The `demo` command has the sample files built in (`include_str!`), so it runs from any folder.

## Golden files

`golden/` holds 29 cases. Each case folder has `args.txt` (the command line), `stdout.txt`, `stderr.txt`, and `exit.txt`, written by the original with `python tools/make_golden.py` (run from this folder, with the original next to it). The inputs are in `golden/inputs/`: the six sample files of the original and seven extra synthetic files (more than 10 parts, low ndc, negative variance estimates, zero measurement error, bad values, a missing column, quoted and reordered columns). Text output must be equal. JSON output must be equal line by line, with one exception: two numbers can differ by one unit in the sixth decimal place. See `golden/README.md`.

## Differences from the original

- New command `demo` (the original has no demo command; its CI runs `study samples/good.csv`).
- No sample generator. The original `tools/gen_samples.py` writes the sample files; the port copies the files in `samples/` and does not port the generator or its stability check.
- Usage errors: the exit code is 2, as in the original, but the usage and help text is shorter than the Python `argparse` text. Option prefixes (`--tol`) and `--opt=value` work; `-h` works.
- Number parsing uses the Rust float and integer parsers. Python also accepts underscores (`1_000.5`) and some non-ASCII digits; the port reports these as GRR002.
- A lone CR inside an unquoted CSV field ends the record in the port; the Python `csv` module stops with an error.
- The F test uses its own log-gamma function (see design notes). p-values agree to about 1e-13.
- No rule of the original was left out. The original has no HTML or SVG output.

## Limits

Out of scope (the same as the original): nested (destructive) studies; unbalanced or missing-cell ANOVA; attribute agreement (kappa); bias, linearity, and stability studies; type 1 gage study (Cg, Cgk); total variation from a known process sigma; charts or SVG output; spreadsheet (.xlsx) input; confidence intervals on variance components; more than 3 operators or trials. The avr method needs 2 to 10 parts. With `--method avr` and more than 10 parts, no method can run and the exit code is 2.

The tool prints a calculated result band only. It does not decide if a gage is fit for use.

## References

- AIAG Measurement Systems Analysis (MSA) Reference Manual, 4th Edition, 2010. Source of the average-and-range form, the K constants, the acceptance bands, and ndc. No tables, figures, or example data are copied.
- ISO 22514-7:2021, capability of measurement processes. Context only. The tool does not calculate its indices.
- NIST/SEMATECH e-Handbook of Statistical Methods, section 2.4 (gauge R&R studies) and section 1.3.6.6.5 (F distribution).

All data is synthetic. The tool calculates the numbers; a qualified person decides if a measurement system is fit for use.

## License

MIT. See `LICENSE`.
