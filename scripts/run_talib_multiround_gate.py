#!/usr/bin/env python3
"""Repeat TA-Lib gates; require strict case medians for formula/core workloads."""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any

from summarize_talib_rounds import load_rounds, render_markdown, summarize


ROOT = Path(__file__).resolve().parents[1]


def run_gate(
    *,
    name: str,
    script: str,
    rounds: int,
    sizes: list[int],
    output_dir: Path,
    output_flag: str,
    json_name: str,
) -> dict[str, Any]:
    gate_dir = output_dir / name
    raw_dir = gate_dir / "runs"
    raw_dir.mkdir(parents=True, exist_ok=True)
    round_results = []

    for number in range(1, rounds + 1):
        run_dir = raw_dir / f"run{number}"
        run_dir.mkdir(parents=True, exist_ok=True)
        json_path = run_dir / json_name
        log_path = raw_dir / f"r{number}.log"
        command = [
            sys.executable,
            str(ROOT / "scripts" / script),
            "--sizes",
            *(str(size) for size in sizes),
            output_flag,
            str(json_path if output_flag == "--output" else run_dir),
        ]
        with log_path.open("w", encoding="utf-8") as log:
            result = subprocess.run(
                command,
                cwd=ROOT,
                stdout=log,
                stderr=subprocess.STDOUT,
                check=False,
            )
        if not json_path.is_file():
            raise RuntimeError(
                f"{name} round {number} did not write {json_path}; "
                f"see {log_path} (exit {result.returncode})"
            )
        shutil.copy2(json_path, gate_dir / f"r{number}.json")
        round_results.append(
            {
                "round": number,
                "exit_code": result.returncode,
                "report": str((gate_dir / f"r{number}.json").relative_to(output_dir)),
                "log": str(log_path.relative_to(output_dir)),
            }
        )

    # Every matched case is release-blocking. Aggregate speedups must never
    # hide one formula or indicator that is slower than its TA-Lib counterpart.
    gate_summary = summarize(load_rounds(gate_dir, rounds))
    gate_summary["single_round_exit_codes"] = [row["exit_code"] for row in round_results]
    summary_json = gate_dir / "summary.json"
    summary_md = gate_dir / "summary.md"
    summary_json.write_text(
        json.dumps(gate_summary, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    summary_md.write_text(render_markdown(gate_summary), encoding="utf-8")
    return {
        "name": name,
        "rounds": round_results,
        "summary": gate_summary,
        "summary_json": str(summary_json.relative_to(output_dir)),
        "summary_markdown": str(summary_md.relative_to(output_dir)),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rounds", type=int, default=20)
    parser.add_argument(
        "--output-dir",
        type=Path,
        default=Path("dist/bench/talib-multiround-gate"),
    )
    parser.add_argument(
        "--release-sizes",
        type=int,
        nargs="+",
        default=[1_000, 10_000, 100_000, 1_000_000],
    )
    parser.add_argument(
        "--all-current-sizes",
        type=int,
        nargs="+",
        default=[1_000, 100_000, 1_000_000],
    )
    args = parser.parse_args()
    if args.rounds < 3:
        parser.error("--rounds must be at least 3 to compute a meaningful median")

    output_dir = args.output_dir.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    results = []
    try:
        results.append(
            run_gate(
                name="release-formula-core",
                script="benchmark_talib_release_gate.py",
                rounds=args.rounds,
                sizes=args.release_sizes,
                output_dir=output_dir,
                output_flag="--output-dir",
                json_name="talib-release-gate.json",
            )
        )
        results.append(
            run_gate(
                name="all-current-public-overlap",
                script="benchmark_talib_all_current_gate.py",
                rounds=args.rounds,
                sizes=args.all_current_sizes,
                output_dir=output_dir,
                output_flag="--output",
                json_name="all-current-gate.json",
            )
        )
    except (OSError, RuntimeError, ValueError, KeyError) as exc:
        print(f"multiround gate failed: {exc}", file=sys.stderr)
        return 2

    manifest = {
        "round_count": args.rounds,
        "gates": [
            {
                "name": result["name"],
                "rounds": result["rounds"],
                "summary_json": result["summary_json"],
                "summary_markdown": result["summary_markdown"],
                "median_observation_geomean_speedup_x": result["summary"][
                    "median_observation_geomean_speedup_x"
                ],
                "strict_case_medians_required": True,
                "strict_case_kinds": result["summary"].get("strict_case_kinds"),
                "slow_median_count": len(
                    result["summary"]["strict_median_slow_observations"]
                ),
                "slow_median_cases": result["summary"][
                    "strict_median_slow_observations"
                ],
                "reported_non_blocking_slow_median_count": len(
                    result["summary"].get(
                        "non_blocking_median_slow_observations", []
                    )
                ),
                "reported_non_blocking_slow_median_cases": result["summary"].get(
                    "non_blocking_median_slow_observations", []
                ),
            }
            for result in results
        ],
    }
    manifest_path = output_dir / "summary.json"
    manifest_path.write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    print(json.dumps(manifest, indent=2, ensure_ascii=False))
    blocking_slow_cases = any(
        gate["strict_case_medians_required"] and gate["slow_median_cases"]
        for gate in manifest["gates"]
    )
    current_overlap_below_floor = any(
        gate["name"] == "all-current-public-overlap"
        and gate["median_observation_geomean_speedup_x"] <= 1.0
        for gate in manifest["gates"]
    )
    return 2 if blocking_slow_cases or current_overlap_below_floor else 0


if __name__ == "__main__":
    raise SystemExit(main())
