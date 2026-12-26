#!/usr/bin/env python3
"""Generate Go reference artifacts from pinned Git objects in isolated trees."""

import argparse
import csv
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

BASE = Path(__file__).resolve().parent
FRAMEWORK = "5117d07fecbe5ebe6a6fbc556527044920b65cc5"
STICKERS = "df8702aaac64032aad39bce0287de3b5e4318c85"


def archive(repo, revision, destination):
    destination.mkdir()
    with tempfile.TemporaryFile() as blob:
        subprocess.run(["git", "-C", repo, "archive", revision], stdout=blob, check=True)
        blob.seek(0)
        with tarfile.open(fileobj=blob) as files:
            files.extractall(destination, filter="data")


def go(args, cwd):
    env = {**os.environ, "GOWORK": "off", "GOFLAGS": "-mod=readonly", "TERM": "xterm-256color", "COLORTERM": "truecolor"}
    return subprocess.check_output(["go", *args], cwd=cwd, env=env)


def probe(directory, name):
    output = directory / f"albireo-fixture-{name}"
    output.mkdir()
    for source in (name, "screen"):
        shutil.copy(BASE / "reference" / (source + ".go"), output)
    data = json.loads(go(["run", "./" + output.name], directory))
    # One complete snapshot per line keeps diffs local and permits streaming.
    return ("[\n" + ",\n".join(json.dumps(x, separators=(",", ":"), ensure_ascii=False) for x in data) + "\n]\n").encode()


def reconcile(source, root, prefix):
    """Run the source tests and reconcile discoverable test names with the AST."""
    records = map(json.loads, go(["test", "-json", "-count=1", "./..."], root).splitlines())
    passed = {(r["Package"], r["Test"]) for r in records if r["Action"] == "pass" and "Test" in r}
    missing = []
    count = 0
    for row in csv.DictReader(io.StringIO(source.decode()), delimiter="\t"):
        if row["kind"] not in ("test", "example"):
            continue
        path = Path(row["source"].rsplit(":", 1)[0])
        pkg = prefix + "/" + str(path.parent)
        if (pkg, row["symbol"]) not in passed:
            missing.append(pkg + "." + row["symbol"])
        count += 1
    if missing:
        raise RuntimeError(f"unreconciled oracle tests: {missing}")
    print(f"Reconciled {count} source tests and examples with Go test output.", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--framework", required=True, type=Path)
    parser.add_argument("--stickers", required=True, type=Path)
    parser.add_argument("--check", action="store_true", help="compare without writing")
    parser.add_argument("--run-framework-tests", action="store_true", help="execute and reconcile the pinned framework tests")
    args = parser.parse_args()
    results = {}
    with tempfile.TemporaryDirectory(prefix="albireo-oracle-") as tmp:
        work = Path(tmp)
        fw, st = work/"framework", work/"stickers"
        archive(args.framework, FRAMEWORK, fw)
        archive(args.stickers, STICKERS, st)
        for name, root in [("framework", fw), ("stickers", st)]:
            print(f"Reading pinned {name} syntax and public tests", flush=True)
            results[f"{name}-inventory.tsv"] = go(["run", str(BASE/"reference/inventory.go"), str(root)], root)
        if args.run_framework_tests:
            reconcile(results["framework-inventory.tsv"], fw, "github.com/tmctec/tuiframework")
        results["palettes.json"] = go(["run", str(BASE/"reference/palettes.go")], fw)
        for pkg, root in [("framework", fw), ("navigation", fw), ("layout", fw), ("presentation", fw), ("demos", st/"example")]:
            print(f"Rendering {pkg} with its locked dependency versions", flush=True)
            results[f"{pkg}.json"] = probe(root,pkg)
        demo = fw / "examples" / "example-demo"
        shutil.copy(BASE / "reference" / "showcase.go", demo / "albireo_probe_test.go")
        demo_run = go(["test", "-v", "-count=1", "-run", "^TestAlbireoShowcase$", "."], demo)
        records = [json.loads(line.removeprefix(b"ALBIREO-DEMO ")) for line in demo_run.splitlines() if line.startswith(b"ALBIREO-DEMO ")]
        if len(records) != 24:
            raise RuntimeError("framework example did not complete the expected trace")
        results["showcase.json"] = (json.dumps(records, indent=2) + "\n").encode()
        for index, (name, data) in enumerate(results.items(), 1):
            print("##ITERATE-PROGRESS## " + json.dumps({"done":index,"total":len(results),"message":name}), flush=True)
            path = BASE/"fixtures"/name
            if args.check:
                if not path.exists() or path.read_bytes()!=data:
                    print(f"Reference mismatch: {path}", file=sys.stderr)
                    return 1
            else:
                path.write_bytes(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
