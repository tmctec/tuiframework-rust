#!/usr/bin/env python3
"""Check every in-scope Stickers declaration or source case against a passing Rust test."""
import csv
from collections import defaultdict
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
DIRECTORY = ROOT / "conformance"


def read(name):
    with (DIRECTORY / name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    inventory = read("fixtures/stickers-inventory.tsv")
    scoped = {
        (r["package"], r["symbol"], r["source"])
        for r in inventory
        if not r["source"].startswith(("example/demo-4-table-", "example/demo-5-table-"))
    }
    seen = set()
    tests = defaultdict(set)
    for row in read("layout-source-evidence.tsv"):
        key = (row["package"], row["go_symbol"], row["go_source"])
        if key in seen or key not in scoped or not row["rust_surface"]:
            raise ValueError(f"Unrecognized or duplicate layout mapping: {key}")
        seen.add(key)
        for proof in row["rust_test"].split(","):
            target, test = proof.split("::", 1)
            tests[target].add(test)
    if seen != scoped:
        raise ValueError(f"Missing source mappings: {sorted(scoped - seen)}")
    pty = tests.pop("gallery_pty", set())
    if pty:
        result = subprocess.run(["make","test-terminal"],cwd=ROOT,check=True,text=True,stdout=subprocess.PIPE)
        passed = set(re.findall(r"^(demo(?:-\d+)?) passed$",result.stdout,re.MULTILINE))
        if pty - passed:
            raise ValueError(f"Missing passing standalone targets: {sorted(pty - passed)}")
    for target, names in sorted(tests.items()):
        cmd = ["cargo", "test", "--locked", "--offline", "--test",target, "--", "--format", "pretty"]
        result = subprocess.run(cmd, check=True, text=True, stdout=subprocess.PIPE, cwd=ROOT)
        passed = set(re.findall(r"^test (\S+) \.\.\. ok$",result.stdout, re.MULTILINE))
        if names - passed:
            raise ValueError(f"{target}: missing test results {sorted(names - passed)}")
    print(f"{len(scoped)} reviewed Stickers rows, {sum(map(len, tests.values()))} passing Rust tests, {len(pty)} PTY entry points, "
          f"{len(inventory)-len(scoped)} rows in standalone table demos 4 and 5.")


if __name__ == "__main__":
    main()
