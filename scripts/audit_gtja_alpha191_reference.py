#!/usr/bin/env python3
"""Compare the checked-in GTJA formula manifest with an external reference module.

The reference file is supplied by the caller and is never copied into the repo.
This audit compares formula-comment text only; it is not a numerical oracle.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "tests" / "golden" / "gtja_alpha191" / "formulas_v1.json"
FORMULA_MARKER = re.compile(r"^\s*//\s*alpha\s+(\d+)\b", re.IGNORECASE)
COMMENT = re.compile(r"^\s*//\s?(.*)$")
FUNCTION = re.compile(r"^\s*def\s+gtjaAlpha", re.IGNORECASE)


def read_formula_comments(path: Path) -> dict[str, str]:
    lines = path.read_text(encoding="utf-8-sig").splitlines()
    formulas: dict[str, str] = {}
    for index, line in enumerate(lines):
        marker = FORMULA_MARKER.match(line)
        if marker is None:
            continue

        name = f"Alpha{int(marker.group(1))}"
        if name in formulas:
            raise ValueError(f"duplicate reference marker for {name}")

        for candidate in lines[index + 1 :]:
            if FUNCTION.match(candidate):
                break
            if not candidate.strip():
                continue
            comment = COMMENT.match(candidate)
            if comment is None:
                break
            expression = comment.group(1).strip()
            if expression:
                # The official module may add explanatory comment lines after
                # the formula. Its formula line is the first nonempty comment.
                formulas[name] = expression
                break

    return formulas


def normalize(expression: str) -> str:
    return re.sub(r"\s+", "", expression).upper()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path, help="path to the external GTJA reference module")
    parser.add_argument(
        "--strict-exact",
        action="store_true",
        help="return failure when any formula comment differs after whitespace/case normalization",
    )
    args = parser.parse_args()

    try:
        manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))["formulas"]
        reference = read_formula_comments(args.reference)
    except (OSError, UnicodeError, json.JSONDecodeError, KeyError, ValueError) as exc:
        print(f"audit input error: {exc}", file=sys.stderr)
        return 2

    expected = {f"Alpha{number}" for number in range(1, 192)}
    missing = sorted(expected - set(reference), key=lambda name: int(name[5:]))
    extra = sorted(set(reference) - expected)
    if missing or extra:
        print(f"reference coverage error: missing={missing}; extra={extra}", file=sys.stderr)
        return 2

    mismatches = [
        name
        for name in sorted(expected, key=lambda item: int(item[5:]))
        if name not in manifest or normalize(manifest[name]) != normalize(reference[name])
    ]
    match_count = len(expected) - len(mismatches)
    print(f"reference entries: {len(reference)}")
    print(f"normalized text matches: {match_count}/191")
    print(f"text differences requiring review: {len(mismatches)}/191")
    if mismatches:
        print("different formulas: " + ", ".join(mismatches))
    if args.strict_exact and mismatches:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
