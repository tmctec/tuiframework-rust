#!/usr/bin/env python3
"""Verify reviewed Go-to-Rust mappings against the pinned inventory and passing tests."""
import argparse
import csv
from collections import defaultdict
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
DIRECTORY = ROOT / "conformance"


def rows(path):
    with path.open() as source:
        return list(csv.DictReader(source, delimiter="\t"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pending", action="store_true", help="list framework rows awaiting review")
    parser.add_argument("--require-complete", action="store_true",
                        help="fail if any framework inventory row lacks passing evidence")
    args = parser.parse_args()
    inventory = {(r["package"], r["symbol"], r["source"])
                 for r in rows(DIRECTORY / "fixtures/framework-inventory.tsv")}
    reviewed = set()
    targets = defaultdict(set)
    for row in rows(DIRECTORY / "source-evidence.tsv"):
        key = (row["package"], row["go_symbol"], row["go_source"])
        if key not in inventory or key in reviewed or not row["rust_surface"]:
            raise ValueError(f"unknown, duplicate or incomplete mapping: {key}")
        reviewed.add(key)
        target, name = row["rust_test"].split("::", 1)
        targets[target].add(name)
    benchmarks = targets.pop("bench-render", set())
    if benchmarks:
        result = subprocess.run(["cargo", "bench", "--offline", "--locked", "--bench", "render"],
                                cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE)
        measured = set(re.findall(r"^(.+): [1-9][0-9]* ns/op \([1-9][0-9]* iterations\)$",
                                  result.stdout, re.MULTILINE))
        if benchmarks - measured:
            raise ValueError(f"missing measured benchmarks: {sorted(benchmarks - measured)}")
    for target, names in sorted(targets.items()):
        selection = ["--lib"] if target == "lib" else ["--test", target]
        command = ["cargo", "test", "--offline", "--locked", *selection,
                   "--", "--format", "pretty"]
        result = subprocess.run(command, cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE)
        passed = set(re.findall(r"^test (\S+) \.\.\. ok$", result.stdout, re.MULTILINE))
        if names - passed:
            raise ValueError(f"{target}: missing passing tests: {sorted(names - passed)}")
    pending = sorted(inventory - reviewed)
    print(f"{len(reviewed)} framework source rows have verified test mappings; {len(pending)} await review.")
    if args.pending:
        for key in pending:
            print("\t".join(key))
    return int(args.require_complete and bool(pending))


if __name__ == "__main__":
    sys.exit(main())
