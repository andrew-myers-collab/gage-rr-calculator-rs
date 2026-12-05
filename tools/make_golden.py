"""Run the original Python tool on golden/inputs and save the outputs.

Run from the root of this repository, with the original repository
`gage-rr-calculator` next to it:  python tools/make_golden.py
"""
import os
import subprocess
import sys
from pathlib import Path

ORIGINAL = Path("..") / "gage-rr-calculator"

# case name -> arguments for the original command line
CASES = {
    "good_json": ["study", "golden/inputs/good.csv", "--format", "json"],
    "good_text": ["study", "golden/inputs/good.csv"],
    "marginal_tol2_json": ["study", "golden/inputs/marginal.csv", "--tolerance", "2.0", "--format", "json"],
    "marginal_tol2_text": ["study", "golden/inputs/marginal.csv", "--tolerance", "2.0"],
    "marginal_text": ["study", "golden/inputs/marginal.csv"],
    "interaction_json": ["study", "golden/inputs/interaction.csv", "--format", "json"],
    "outlier_range_json": ["study", "golden/inputs/outlier_range.csv", "--format", "json"],
    "unbalanced_json": ["study", "golden/inputs/unbalanced.csv", "--format", "json"],
    "unbalanced_text": ["study", "golden/inputs/unbalanced.csv"],
    "unbalanced_check_text": ["check", "golden/inputs/unbalanced.csv"],
    "worked_tol4_json": ["study", "golden/inputs/worked.csv", "--tolerance", "4.0", "--format", "json"],
    "worked_text": ["study", "golden/inputs/worked.csv"],
    "worked_alpha1_json": ["study", "golden/inputs/worked.csv", "--alpha", "1", "--format", "json"],
    "wide12_json": ["study", "golden/inputs/wide12.csv", "--format", "json"],
    "wide12_avr_json": ["study", "golden/inputs/wide12.csv", "--method", "avr", "--format", "json"],
    "low_ndc_json": ["study", "golden/inputs/low_ndc.csv", "--format", "json"],
    "low_ndc_text": ["study", "golden/inputs/low_ndc.csv", "--tolerance", "0.5"],
    "bad_value_check_json": ["check", "golden/inputs/bad_value.csv", "--format", "json"],
    "missing_col_check_json": ["check", "golden/inputs/missing_col.csv", "--format", "json"],
    "messy_check_json": ["check", "golden/inputs/messy.csv", "--format", "json"],
    "messy_anova_json": ["study", "golden/inputs/messy.csv", "--method", "anova", "--format", "json"],
    "dup_trial_check_text": ["check", "golden/inputs/dup_trial.csv"],
    "all_equal_check_json": ["check", "golden/inputs/all_equal.csv", "--format", "json"],
    "good_check_text": ["check", "golden/inputs/good.csv"],
    "neg_var_json": ["study", "golden/inputs/neg_var.csv", "--format", "json"],
    "neg_var_text": ["study", "golden/inputs/neg_var.csv"],
    "perfect_json": ["study", "golden/inputs/perfect.csv", "--format", "json"],
    "perfect_text": ["study", "golden/inputs/perfect.csv"],
    "constants": ["constants"],
}


def main():
    env = dict(os.environ, PYTHONPATH=str(ORIGINAL), PYTHONIOENCODING="utf-8",
               PYTHONDONTWRITEBYTECODE="1")
    for name, args in CASES.items():
        proc = subprocess.run([sys.executable, "-m", "grr", *args], capture_output=True,
                              text=True, encoding="utf-8", env=env)
        out = Path("golden") / name
        out.mkdir(parents=True, exist_ok=True)
        (out / "args.txt").write_text("\n".join(args) + "\n", encoding="utf-8", newline="\n")
        (out / "stdout.txt").write_text(proc.stdout, encoding="utf-8", newline="\n")
        (out / "stderr.txt").write_text(proc.stderr, encoding="utf-8", newline="\n")
        (out / "exit.txt").write_text(f"{proc.returncode}\n", encoding="utf-8", newline="\n")
        print(f"{name}: exit {proc.returncode}")


if __name__ == "__main__":
    main()
