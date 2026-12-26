#!/usr/bin/env python3
"""Replay pinned reference rows and list the Rust tests that compare each row."""
import argparse
import csv
import difflib
import io
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def canonical(row):
    return json.dumps(row, sort_keys=True, separators=(",", ":"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare the result with fixture-report.tsv")
    args = parser.parse_args()
    command = ["cargo", "test", "--locked", "--offline", "--tests", "--example",
               "example-demo", "--", "--nocapture", "--test-threads=1"]
    result = subprocess.run(command, cwd=ROOT, env=dict(os.environ, ALBIREO_REPORT="1"),
                            stdout=subprocess.PIPE, text=True)
    if result.returncode:
        sys.stderr.write(result.stdout)
        return result.returncode
    observed = {}
    marker = "ALBIREO-OBSERVED\t"
    for line in result.stdout.splitlines():
        if marker in line:
            name, record = line.split(marker, 1)[1].split("\t", 1)
            observed.setdefault(canonical(json.loads(record)), set()).add(name)

    table = io.StringIO()
    writer = csv.writer(table, delimiter="\t", lineterminator="\n")
    writer.writerow(["fixture", "row", "case", "passing_rust_tests"])
    missing = []
    for fixture in sorted((ROOT / "conformance/fixtures").glob("*.json")):
        for number, row in enumerate(json.loads(fixture.read_text()), 1):
            names = observed.get(canonical(row))
            name = row.get("case") or row.get("Name") or row["event"]
            if names:
                writer.writerow([fixture.name, number, name, ", ".join(sorted(names))])
            else:
                missing.append(f"{fixture.name} row {number} ({name})")
    if missing:
        sys.stderr.write("No completed Rust comparison for " + ", ".join(missing) + "\n")
        return 1
    if args.check:
        saved = (ROOT / "conformance/fixture-report.tsv").read_text().splitlines(keepends=True)
        actual = table.getvalue().splitlines(keepends=True)
        if saved != actual:
            sys.stderr.writelines(difflib.unified_diff(saved, actual, "fixture-report.tsv", "observed"))
            return 1
    else:
        sys.stdout.write(table.getvalue())
    return 0


if __name__ == "__main__":
    sys.exit(main())
