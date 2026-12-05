# Golden files

Each folder (other than `inputs/`) is one case:

- `args.txt`: the command line, one argument per line.
- `stdout.txt`, `stderr.txt`, `exit.txt`: the output and the exit code of the original Python tool `gage-rr-calculator`.

The original was run on this computer with Python 3.14 by `python tools/make_golden.py` from the root of this repository. The values were not typed by hand.

`inputs/` holds the six sample files of the original (`good`, `marginal`, `interaction`, `outlier_range`, `unbalanced`, `worked`) and these synthetic files made for the port:

| File | Purpose |
|---|---|
| `wide12.csv` | 12 parts: avr skipped (GRR015) |
| `low_ndc.csv` | small part spread: ndc below 5 (GRR011) |
| `neg_var.csv` | negative AV and operator estimates (GRR014) |
| `perfect.csv` | no measurement error: ndc is infinite (JSON null) |
| `bad_value.csv` | bad value, blank value, bad trial, empty part (GRR002, GRR003) |
| `missing_col.csv` | no `trial` column (GRR001) |
| `messy.csv` | quoted fields, reordered and extra columns, blank lines, CR LF |
| `dup_trial.csv` | duplicate trial number and a cell with 3 trials (GRR003) |
| `all_equal.csv` | all values equal (GRR004) |

Clean case: `good_json`. Planted defects: `outlier_range_json`, `neg_var_json`, `bad_value_check_json`. Edge cases: `perfect_json`, `wide12_json`, `worked_tol4_json`.

All data is synthetic.
