#!/usr/bin/env python3
"""Run a 20-round, per-case TA-Lib gate in one installed-wheel process.

The existing paired-candidate runner starts a fresh interpreter for every
round. This gate compares the installed Finkit wheel directly with TA-Lib and
keeps all 20 timed observations in one process, which makes the full 603-case
public gate practical while retaining alternating call order and per-round
medians.
"""

from __future__ import annotations

import argparse
import gc
import importlib.metadata
import json
import math
import statistics
import sys
import time
from pathlib import Path
from typing import Any, Callable

import talib

from benchmark_talib_all_current_gate import extra_cases
from benchmark_talib_full_current_gate import (
    cases as talib_cases,
    data,
    parity,
    parity_tolerance,
)

import finkit


def loops_time(fn: Callable[[], Any], loops: int) -> float:
    last = None
    started = time.perf_counter_ns()
    for _ in range(loops):
        last = fn()
    elapsed = time.perf_counter_ns() - started
    if last is None:
        raise RuntimeError("benchmark returned None")
    return elapsed / loops / 1_000.0


def measure_rounds(
    left: Callable[[], Any],
    right: Callable[[], Any],
    *,
    rounds: int,
    target_us: float,
    max_loops: int,
) -> tuple[list[float], list[float], list[int]]:
    for _ in range(2):
        left()
        right()
    # A single-call probe can include a scheduler interruption, page fault, or
    # one-time runtime cost.  That can shrink the timed batches by an order of
    # magnitude and make short arrays look slower or faster depending on noise.
    # Probe a small batch several times and use the median per-call estimate.
    was_enabled = gc.isenabled()
    gc.disable()
    try:
        probe_loops = 4
        left_probe = statistics.median(
            loops_time(left, probe_loops) for _ in range(3)
        )
        right_probe = statistics.median(
            loops_time(right, probe_loops) for _ in range(3)
        )
        probe_us = max(left_probe, right_probe)
        loops = max(1, min(max_loops, int(target_us / max(probe_us, 0.001))))
        left_samples: list[float] = []
        right_samples: list[float] = []
        for round_number in range(rounds):
            if round_number % 2:
                right_samples.append(loops_time(right, loops))
                left_samples.append(loops_time(left, loops))
            else:
                left_samples.append(loops_time(left, loops))
                right_samples.append(loops_time(right, loops))
    finally:
        if was_enabled:
            gc.enable()
    return left_samples, right_samples, [loops] * rounds


def run(args: argparse.Namespace) -> dict[str, Any]:
    selected = {name.upper() for name in args.only} if args.only else None
    repo_root = Path(__file__).resolve().parents[1]
    coverage_contract = json.loads(
        (repo_root / "tests" / "contracts" / "talib_coverage_matrix_v1.json").read_text(
            encoding="utf-8"
        )
    )
    expected_names = {
        name.upper()
        for name in coverage_contract["surfaces"]["numeric_reference"]["indicators"]
    }
    expected_count = coverage_contract["surfaces"]["numeric_reference"]["expected_count"]
    if len(expected_names) != expected_count:
        raise RuntimeError("TA-Lib coverage contract has an inconsistent API count")
    if selected is not None:
        unknown = sorted(selected - expected_names)
        if unknown:
            raise ValueError("unknown TA-Lib benchmark name(s): " + ", ".join(unknown))
        expected_names &= selected
    actual_talib_python = importlib.metadata.version("TA-Lib")
    actual_talib_core = getattr(talib, "__ta_version__", b"unknown")
    if isinstance(actual_talib_core, bytes):
        actual_talib_core = actual_talib_core.decode("ascii", errors="replace")
    if actual_talib_python != coverage_contract["python_reference_version"] or not str(
        actual_talib_core
    ).startswith(coverage_contract["talib_core_version"]):
        raise RuntimeError(
            "TA-Lib reference mismatch: expected Python/C "
            f"{coverage_contract['python_reference_version']}/"
            f"{coverage_contract['talib_core_version']}, got "
            f"{actual_talib_python}/{actual_talib_core}"
        )
    rows: list[dict[str, Any]] = []
    errors: list[str] = []
    parity_failures: list[str] = []
    cases_seen: set[tuple[str, int]] = set()

    was_enabled = gc.isenabled()
    gc.disable()
    try:
        for size in args.sizes:
            open_, high, low, close, volume = data(size)
            all_cases = talib_cases(open_, high, low, close, volume) + extra_cases(
                open_, high, low, close, volume
            )
            for name, finkit_fn, talib_fn in all_cases:
                name = name.upper()
                case_key = (name, size)
                if case_key in cases_seen or (selected is not None and name not in selected):
                    continue
                if not callable(getattr(talib, name, None)):
                    continue
                cases_seen.add(case_key)
                try:
                    actual = finkit_fn()
                    expected = talib_fn()
                    rtol, atol = parity_tolerance(name)
                    ok, mask_equal, max_abs, max_rel = parity(
                        actual, expected, rtol=rtol, atol=atol
                    )
                    if not ok:
                        parity_failures.append(
                            f"{name}:n={size}:mask={mask_equal}:"
                            f"abs={max_abs:.3e}:rel={max_rel:.3e}"
                        )

                    finkit_samples, talib_samples, loops = measure_rounds(
                        finkit_fn,
                        talib_fn,
                        rounds=args.rounds,
                        target_us=args.target_us,
                        max_loops=args.max_loops,
                    )
                    speedups = [
                        ta / fk for fk, ta in zip(finkit_samples, talib_samples) if fk > 0
                    ]
                    rows.append(
                        {
                            "name": name,
                            "n": size,
                            "rounds": args.rounds,
                            "finkit_us": statistics.median(finkit_samples),
                            "talib_us": statistics.median(talib_samples),
                            "finkit_speedup_x": statistics.median(speedups),
                            "finkit_faster_rounds": sum(
                                ta > fk for fk, ta in zip(finkit_samples, talib_samples)
                            ),
                            "loops_min": min(loops),
                            "loops_max": max(loops),
                            "parity": ok,
                            "mask_equal": mask_equal,
                            "max_abs": max_abs,
                            "max_rel": max_rel,
                        }
                    )
                except Exception as exc:  # record every selected case and finish the gate
                    errors.append(f"{name}:n={size}:{type(exc).__name__}:{exc}")
    finally:
        if was_enabled:
            gc.enable()

    slow = [row for row in rows if row["finkit_speedup_x"] <= 1.0]
    expected_observations = len(expected_names) * len(args.sizes)
    if len(rows) != expected_observations:
        errors.append(
            f"coverage mismatch: observed {len(rows)} rows, expected {expected_observations}"
        )
    geomean = (
        math.exp(statistics.mean(math.log(row["finkit_speedup_x"]) for row in rows))
        if rows and all(row["finkit_speedup_x"] > 0 for row in rows)
        else 0.0
    )
    result = {
        "gate": "public-overlap-current-wheel",
        "rounds": args.rounds,
        "sizes": args.sizes,
        "per_round_target_us": args.target_us,
        "max_loops": args.max_loops,
        "timing_method": "20 alternating rounds; loop count calibrated from the median of three four-call batches per side",
        "case_count": len({row["name"] for row in rows}),
        "expected_case_count": len(expected_names),
        "observation_count": len(rows),
        "errors": errors,
        "parity_failures": parity_failures,
        "slow_observations": slow,
        "all_observations_faster": not slow and not errors and not parity_failures,
        "geomean_finkit_speedup": geomean,
        "python": sys.version,
        "finkit_module": str(Path(finkit.__file__).resolve()),
        "finkit_version": importlib.metadata.version("qx-finkit"),
        "talib_python_version": importlib.metadata.version("TA-Lib"),
        "talib_core_version": str(actual_talib_core),
        "rows": rows,
    }
    output = Path(args.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(
        json.dumps(
            {
                key: result[key]
                for key in (
                    "case_count",
                    "observation_count",
                    "rounds",
                    "errors",
                    "parity_failures",
                    "slow_observations",
                    "all_observations_faster",
                    "geomean_finkit_speedup",
                )
            }
            | {"output": str(output)},
            indent=2,
            ensure_ascii=False,
        )
    )
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sizes", nargs="+", type=int, default=[1_000, 100_000, 1_000_000])
    parser.add_argument("--only", nargs="+", help="benchmark selected TA-Lib API names")
    parser.add_argument("--rounds", type=int, default=20)
    parser.add_argument("--target-us", type=float, default=5_000.0)
    parser.add_argument("--max-loops", type=int, default=20_000)
    parser.add_argument("--output", required=True)
    args = parser.parse_args()
    if args.rounds < 3 or args.target_us <= 0 or args.max_loops < 1:
        parser.error("rounds must be >= 3, target-us > 0, and max-loops >= 1")
    result = run(args)
    return 0 if result["all_observations_faster"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
