#!/usr/bin/env python3
"""Compare canonical state and cell runs from the Go and Rust drivers."""

import argparse
from itertools import islice
import json
import sys


def differences(expected, actual, path):
    if type(expected) is not type(actual):
        yield f"{path}: expected {type(expected).__name__}, got {type(actual).__name__}"
    elif isinstance(expected, dict):
        for key in sorted(expected.keys() | actual.keys()):
            child = f"{path}.{key}"
            if key not in expected:
                yield f"{child}: unexpected"
            elif key not in actual:
                yield f"{child}: missing"
            else:
                yield from differences(expected[key], actual[key], child)
    elif isinstance(expected, list):
        if len(expected) != len(actual):
            yield f"{path}.length: expected {len(expected)}, got {len(actual)}"
        for index, (left, right) in enumerate(zip(expected, actual)):
            yield from differences(left, right, f"{path}[{index}]")
    elif expected != actual:
        yield f"{path}: expected {expected!r}, got {actual!r}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ["expected", "actual"]:
        parser.add_argument(name, type=argparse.FileType("r", encoding="utf-8"))
    args = parser.parse_args()
    expected, actual = json.load(args.expected), json.load(args.actual)
    if not isinstance(expected, list) or any(not isinstance(entry, dict) or "case" not in entry for entry in expected):
        errors = list(islice(differences(expected, actual, "value"), 12))
    else:
        errors = []
        if not isinstance(actual, list):
            errors.append("expected a snapshot sequence")
        else:
            if len(expected) != len(actual):
                errors.append(f"snapshot count: expected {len(expected)}, got {len(actual)}")
            for one, two in zip(expected, actual):
                case = one["case"]
                if not isinstance(two, dict):
                    errors.append(f"{case}: expected a snapshot object")
                    continue
                # Give state and frame their own diagnostic budget.
                for field in sorted(one.keys() | two.keys()):
                    if field not in one or field not in two:
                        errors.append(f"{case}.{field}: field presence differs")
                    else:
                        errors.extend(islice(differences(one[field], two[field], f"{case}.{field}"), 3))
                if len(errors) >= 30:
                    break
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"Matched {len(expected)} entries.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
