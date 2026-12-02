#!/usr/bin/env python3
"""Aggregate independent TA-Lib full-gate JSON runs by API and input size."""

from __future__ import annotations

import argparse
import json
import math
import statistics
from pathlib import Path
from typing import Any


def case_key(row: dict[str, Any]) -> tuple[str, str, int]:
    return (str(row.get("kind", "indicator")), str(row["name"]), int(row["n"]))


def normalized_speedup(row: dict[str, Any]) -> float:
    """Return TA-Lib/reference latency divided by Finkit latency."""
    if "finkit_speedup_x" in row:
        return float(row["finkit_speedup_x"])
    for field in ("finkit_over_talib_x", "finkit_over_reference_x"):
        if field in row:
            ratio = float(row[field])
            if ratio <= 0:
                raise ValueError(f"invalid inverse speed ratio in {field}: {ratio}")
            return 1.0 / ratio
    raise ValueError(f"unrecognized benchmark ratio fields: {sorted(row)}")


def geometric_mean(values: list[float]) -> float:
    if not values or any(not math.isfinite(value) or value <= 0 for value in values):
        raise ValueError("geometric mean requires finite positive values")
    return math.exp(statistics.mean(math.log(value) for value in values))


def load_rounds(directory: Path, count: int) -> list[dict[str, Any]]:
    rounds = []
    for number in range(1, count + 1):
        path = directory / f"r{number}.json"
        try:
            result = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            raise ValueError(f"cannot load round {number} from {path}: {exc}") from exc
        if result.get("errors") or result.get("parity_failures"):
            raise ValueError(
                f"round {number} has API/parity failures: "
                f"errors={result.get('errors')}; parity={result.get('parity_failures')}"
            )
        rows = result.get("rows", [])
        expected_count = result.get("observation_count")
        if expected_count is None:
            expected_count = int(result.get("indicator_observations", 0)) + int(
                result.get("formula_observations", 0)
            )
        coverage_count = result.get("performance_gate", {}).get(
            "expected_observation_count", expected_count
        )
        if not rows or expected_count != len(rows) or coverage_count != len(rows):
            raise ValueError(
                f"round {number} has incomplete observations: "
                f"observed={expected_count}; coverage={coverage_count}; actual={len(rows)}"
            )
        rounds.append(result)

    reference_env = rounds[0].get("environment", {})
    for number, result in enumerate(rounds[1:], start=2):
        if result.get("environment") != reference_env:
            raise ValueError(f"round {number} environment differs from round 1")
        first_keys = {case_key(row) for row in rounds[0]["rows"]}
        current_keys = {case_key(row) for row in result["rows"]}
        if current_keys != first_keys:
            raise ValueError(f"round {number} API/size coverage differs from round 1")
    return rounds


def summarize(
    rounds: list[dict[str, Any]], strict_kinds: set[str] | None = None
) -> dict[str, Any]:
    per_round = []
    observations: dict[tuple[str, str, int], list[dict[str, Any]]] = {}
    for number, result in enumerate(rounds, start=1):
        per_round.append(
            {
                "round": number,
                "geomean_speedup": geometric_mean(
                    [normalized_speedup(row) for row in result["rows"]]
                ),
                "observation_count": len(result["rows"]),
            }
        )
        for row in result["rows"]:
            ratio = normalized_speedup(row)
            if not math.isfinite(ratio) or ratio <= 0:
                raise ValueError(
                    f"invalid speedup for {row['name']}@{row['n']}: {ratio}"
                )
            observations.setdefault(case_key(row), []).append(row)

    medians = []
    for (kind, name, size), rows in sorted(observations.items()):
        ratios = [normalized_speedup(row) for row in rows]
        finkit_latencies = [float(row["finkit_us"]) for row in rows]
        talib_latencies = [float(row["talib_us"]) for row in rows]
        medians.append(
            {
                "name": name,
                "kind": kind,
                "n": size,
                "median_speedup_x": statistics.median(ratios),
                "faster_rounds": sum(ratio > 1.0 for ratio in ratios),
                "round_count": len(rows),
                "minimum_speedup_x": min(ratios),
                "maximum_speedup_x": max(ratios),
                "median_finkit_us": statistics.median(finkit_latencies),
                "median_reference_us": statistics.median(talib_latencies),
                "parity_failures": sum(not bool(row.get("parity")) for row in rows),
            }
        )

    slow = [row for row in medians if row["median_speedup_x"] <= 1.0]
    strict_slow = (
        slow
        if strict_kinds is None
        else [row for row in slow if row["kind"] in strict_kinds]
    )
    non_blocking_slow = [row for row in slow if row not in strict_slow]
    first = rounds[0]
    return {
        "round_count": len(rounds),
        "case_count": len(observations),
        "library_count": len({(kind, name) for kind, name, _ in observations}),
        "observations_per_round": len(first["rows"]),
        "total_observations": sum(len(result["rows"]) for result in rounds),
        "environment": first["environment"],
        "api_errors": sum(len(result.get("errors", [])) for result in rounds),
        "parity_failures": sum(
            len(result.get("parity_failures", [])) for result in rounds
        ),
        "per_round": per_round,
        "median_observation_geomean_speedup_x": geometric_mean(
            [row["median_speedup_x"] for row in medians]
        ),
        "strict_case_kinds": sorted(strict_kinds) if strict_kinds is not None else None,
        "strict_median_slow_observations": strict_slow,
        "non_blocking_median_slow_observations": non_blocking_slow,
        "observations": medians,
    }


def render_markdown(summary: dict[str, Any]) -> str:
    env = summary["environment"]
    lines = [
        f"# TA-Lib full overlap gate: {summary['round_count']}-round median",
        "",
        f"- Environment: {env.get('platform')}; CPU `{env.get('cpu')}`; Python "
        f"{env.get('python')}; NumPy {env.get('numpy')}; TA-Lib "
        f"{env.get('talib_python')} / {env.get('talib_core')}; Finkit {env.get('finkit')}",
        f"- Cases per round: {summary['case_count']}; observations per round: "
        f"{summary['observations_per_round']}; total paired observations: "
        f"{summary['total_observations']}.",
        f"- API errors: {summary['api_errors']}; parity failures: "
        f"{summary['parity_failures']}.",
        f"- Geometric mean of per-observation median speedups: "
        f"{summary['median_observation_geomean_speedup_x']:.6f}×.",
        "- Normalized speedup is TA-Lib/reference latency divided by Finkit latency; values above 1 mean Finkit was faster.",
        "",
        "## Per-round geometric means",
        "",
        "| Round | Geometric mean | Observations |",
        "|---:|---:|---:|",
    ]
    for row in summary["per_round"]:
        lines.append(
            f"| {row['round']} | {row['geomean_speedup']:.6f}× | "
            f"{row['observation_count']} |"
        )

    slow = summary["strict_median_slow_observations"]
    strict_kinds = summary.get("strict_case_kinds")
    strict_label = (
        ", ".join(strict_kinds)
        if strict_kinds is not None
        else "all benchmark kinds"
    )
    lines.extend(
        [
            "",
            f"## Strict gate cases at or below TA-Lib speed ({strict_label})",
            "",
        ]
    )
    if slow:
        lines.extend(
            [
                "| Kind | API/formula | Rows | Median speedup | Faster rounds | Range |",
                "|---|---|---:|---:|---:|---:|",
            ]
        )
        for row in slow:
            lines.append(
                f"| {row['kind']} | {row['name']} | {row['n']} | {row['median_speedup_x']:.8f}× | "
                f"{row['faster_rounds']}/{row['round_count']} | "
                f"{row['minimum_speedup_x']:.6f}–{row['maximum_speedup_x']:.6f}× |"
            )
    else:
        lines.append("None.")

    non_blocking = summary.get("non_blocking_median_slow_observations", [])
    if non_blocking:
        lines.extend(
            [
                "",
                "## Reported slow cases outside the strict gate",
                "",
                "These cases remain visible in the report, but do not block the formula-expression gate.",
                "",
                "| Kind | API/formula | Rows | Median speedup | Faster rounds | Range |",
                "|---|---|---:|---:|---:|---:|",
            ]
        )
        for row in non_blocking:
            lines.append(
                f"| {row['kind']} | {row['name']} | {row['n']} | {row['median_speedup_x']:.8f}× | "
                f"{row['faster_rounds']}/{row['round_count']} | "
                f"{row['minimum_speedup_x']:.6f}–{row['maximum_speedup_x']:.6f}× |"
            )

    lines.extend(
        [
            "",
            "## All per-case medians",
            "",
            "| Kind | API/formula | Rows | Median speedup | Faster rounds | Median Finkit (µs) | Median reference (µs) | Range |",
            "|---|---|---:|---:|---:|---:|---:|---:|",
        ]
    )
    for row in summary["observations"]:
        lines.append(
            f"| {row['kind']} | {row['name']} | {row['n']} | {row['median_speedup_x']:.8f}× | "
            f"{row['faster_rounds']}/{row['round_count']} | "
            f"{row['median_finkit_us']:.3f} | {row['median_reference_us']:.3f} | "
            f"{row['minimum_speedup_x']:.6f}–{row['maximum_speedup_x']:.6f}× |"
        )
    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="directory containing r1.json...rN.json")
    parser.add_argument("--rounds", type=int, required=True)
    parser.add_argument("--output-json", type=Path, required=True)
    parser.add_argument("--output-markdown", type=Path, required=True)
    parser.add_argument(
        "--require-each-case-faster",
        action="store_true",
        help="fail unless every case median is strictly faster than its reference",
    )
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")

    try:
        summary = summarize(load_rounds(args.directory, args.rounds))
    except (KeyError, TypeError, ValueError) as exc:
        parser.error(str(exc))

    args.output_json.parent.mkdir(parents=True, exist_ok=True)
    args.output_markdown.parent.mkdir(parents=True, exist_ok=True)
    args.output_json.write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    args.output_markdown.write_text(render_markdown(summary), encoding="utf-8")
    print(
        json.dumps(
            {
                "rounds": summary["round_count"],
                "observations": summary["total_observations"],
                "api_errors": summary["api_errors"],
                "parity_failures": summary["parity_failures"],
                "median_observation_geomean_speedup_x": summary[
                    "median_observation_geomean_speedup_x"
                ],
                "strict_median_slow_count": len(
                    summary["strict_median_slow_observations"]
                ),
                "strict_median_slow_observations": summary[
                    "strict_median_slow_observations"
                ],
            },
            indent=2,
        )
    )
    return 2 if args.require_each_case_faster and summary["strict_median_slow_observations"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
