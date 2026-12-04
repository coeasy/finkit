#!/usr/bin/env python3
"""Paired, alternating TA-Lib comparisons for installed Finkit candidates."""

from __future__ import annotations

import argparse
import json
import os
import statistics
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
BENCHMARKS = {
    "public-overlap": ROOT / "scripts" / "benchmark_talib_all_current_gate.py",
    "release-core": ROOT / "scripts" / "benchmark_talib_release_gate.py",
}


def row_key(row: dict[str, Any], family: str) -> tuple[Any, ...]:
    if family == "release-core":
        return (row["kind"], row["name"], row["n"])
    return (row["name"], row["n"])


def run_candidate(
    family: str,
    name: str,
    site: str,
    round_number: int,
    names: list[str],
    sizes: list[int],
    output_dir: Path,
) -> dict[str, Any]:
    env = os.environ.copy()
    env["PYTHONPATH"] = site
    output = output_dir / name / f"r{round_number}.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    command = [sys.executable, str(BENCHMARKS[family])]
    command.extend(["--only", *names, "--sizes", *(str(size) for size in sizes)])
    if family == "release-core":
        command.extend(["--output-dir", str(output.parent)])
        report_path = output.parent / "talib-release-gate.json"
    else:
        command.extend(["--output", str(output)])
        report_path = output
    completed = subprocess.run(
        command,
        cwd=ROOT,
        env=env,
        check=False,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    if not report_path.is_file():
        raise RuntimeError(
            f"{name} round {round_number} produced no report "
            f"(exit={completed.returncode}): {completed.stderr[-1000:]}"
        )
    report = json.loads(report_path.read_text(encoding="utf-8"))
    if family == "release-core":
        # Keep each paired round auditable.  The release-gate script writes a
        # fixed filename in its output directory, so snapshot it under the
        # round-specific path before the next run overwrites it.
        output.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    errors = report.get("errors", report.get("api_errors", []))
    parity_failures = report.get("parity_failures", [])
    if errors or parity_failures:
        raise RuntimeError(
            f"{name} round {round_number}: errors={errors}, parity={parity_failures}"
        )
    expected = {(factor, size) for factor in names for size in sizes}
    observed = {(row["name"].upper(), row["n"]) for row in report.get("rows", [])}
    missing = sorted(expected - observed)
    if missing:
        raise RuntimeError(
            f"{name} round {round_number}: missing selected cases {missing}"
        )
    if family == "public-overlap":
        if report.get("observation_count") != len(expected):
            raise RuntimeError(
                f"{name} round {round_number}: observations="
                f"{report.get('observation_count')} expected={len(expected)}"
            )
    return report


def summarize(
    baseline_rounds: list[dict[str, Any]],
    candidate_rounds: list[dict[str, Any]],
    family: str,
) -> list[dict[str, Any]]:
    baseline = [
        {row_key(row, family): row for row in result["rows"]}
        for result in baseline_rounds
    ]
    candidate = [
        {row_key(row, family): row for row in result["rows"]}
        for result in candidate_rounds
    ]
    keys = sorted(baseline[0])
    rows = []
    for key in keys:
        if any(set(result) != set(keys) for result in baseline + candidate):
            raise RuntimeError("paired rounds have different benchmark case sets")
        pairs = [
            (base[key]["finkit_us"], cand[key]["finkit_us"])
            for base, cand in zip(baseline, candidate)
        ]
        ratios = []
        for result in candidate_rounds:
            row = next(row for row in result["rows"] if row_key(row, family) == key)
            speedup = row.get("finkit_speedup_x")
            if speedup is None:
                ratio = row.get(
                    "finkit_over_talib_x", row.get("finkit_over_reference_x")
                )
                speedup = 1.0 / ratio if ratio is not None and ratio > 0 else None
            if speedup is not None and speedup > 0:
                ratios.append(speedup)
        item = {
            "n": key[-1],
            "baseline_median_us": statistics.median(old for old, _ in pairs),
            "candidate_median_us": statistics.median(new for _, new in pairs),
            "candidate_latency_reduction": statistics.median(
                1.0 - new / old for old, new in pairs
            ),
            "candidate_faster_rounds": sum(new < old for old, new in pairs),
            "rounds": len(pairs),
            "candidate_talib_speedup_median": statistics.median(ratios)
            if ratios
            else None,
        }
        if family == "release-core":
            item["kind"], item["name"] = key[:2]
        else:
            item["name"] = key[0]
        rows.append(item)
    return rows


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline-site", required=True)
    parser.add_argument("--candidate-site", required=True)
    parser.add_argument("--names", nargs="+", required=True)
    parser.add_argument("--sizes", nargs="+", type=int, default=[1_000, 100_000, 1_000_000])
    parser.add_argument("--rounds", type=int, default=20)
    parser.add_argument(
        "--family",
        choices=sorted(BENCHMARKS),
        default="public-overlap",
        help="public API overlap or the focused release-gate indicator/formula suite",
    )
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    if args.rounds < 3:
        parser.error("--rounds must be at least 3")

    args.names = [name.upper() for name in args.names]
    output_dir = args.output_dir.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    baseline_rounds = []
    candidate_rounds = []
    for round_number in range(1, args.rounds + 1):
        order = [
            ("baseline", args.baseline_site, baseline_rounds),
            ("candidate", args.candidate_site, candidate_rounds),
        ]
        if round_number % 2 == 0:
            order.reverse()
        for name, site, results in order:
            results.append(
                run_candidate(
                    args.family,
                    name,
                    site,
                    round_number,
                    args.names,
                    args.sizes,
                    output_dir,
                )
            )
        print(f"completed pair {round_number}/{args.rounds}", flush=True)

    report = {
        "family": args.family,
        "rounds": args.rounds,
        "names": args.names,
        "sizes": args.sizes,
        "errors": 0,
        "parity_failures": 0,
        "medians": summarize(baseline_rounds, candidate_rounds, args.family),
    }
    (output_dir / "summary.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
