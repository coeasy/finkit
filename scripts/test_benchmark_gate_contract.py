#!/usr/bin/env python3
"""Regression tests for strict per-indicator benchmark gates."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from benchmark_gate_contract import (
    evaluate_aggregate_performance_rows,
    evaluate_performance_rows,
)
from summarize_talib_rounds import render_markdown, summarize


def row(name: str, size: int, speedup: float) -> dict[str, object]:
    return {"name": name, "n": size, "finkit_speedup_x": speedup}


class BenchmarkGateContractTests(unittest.TestCase):
    def test_speedup_equal_to_floor_passes(self) -> None:
        result = evaluate_performance_rows(
            [row("SMA", 1_000, 1.0)], ["SMA"], minimum_speedup=1.0
        )
        self.assertTrue(result["coverage_pass"])
        self.assertTrue(result["speed_pass"])

    def test_a_single_slow_observation_fails_even_with_a_fast_observation(self) -> None:
        result = evaluate_performance_rows(
            [row("SMA", 1_000, 1.8), row("SMA", 100_000, 0.99)], ["SMA"]
        )
        self.assertFalse(result["speed_pass"])
        self.assertEqual(
            result["below_speed_floor"],
            [{"name": "SMA", "n": 100_000, "finkit_speedup_x": 0.99}],
        )

    def test_missing_or_unexpected_function_fails_coverage(self) -> None:
        result = evaluate_performance_rows(
            [row("SMA", 1_000, 1.1), row("FAKE", 1_000, 2.0)],
            ["SMA", "EMA"],
            expected_sizes=[1_000],
        )
        self.assertFalse(result["coverage_pass"])
        self.assertEqual(result["missing_functions"], ["EMA"])
        self.assertEqual(result["unexpected_functions"], ["FAKE"])
        self.assertEqual(result["missing_observations"], [{"name": "EMA", "n": 1_000}])

    def test_missing_one_function_at_one_size_fails_coverage(self) -> None:
        result = evaluate_performance_rows(
            [row("SMA", 1_000, 1.1), row("SMA", 100_000, 1.2), row("EMA", 1_000, 1.1)],
            ["SMA", "EMA"],
            expected_sizes=[1_000, 100_000],
        )
        self.assertFalse(result["coverage_pass"])
        self.assertEqual(result["missing_observations"], [{"name": "EMA", "n": 100_000}])

    def test_invalid_speed_measurement_fails_instead_of_being_ignored(self) -> None:
        result = evaluate_performance_rows(
            [row("SMA", 1_000, float("nan"))], ["SMA"]
        )
        self.assertFalse(result["speed_pass"])
        self.assertEqual(
            result["invalid_speed_rows"][0]["reason"],
            "non_finite_or_non_positive_speedup",
        )

    def test_aggregate_gate_allows_slow_rows_when_geomean_exceeds_floor(self) -> None:
        result = evaluate_aggregate_performance_rows(
            [row("SMA", 1_000, 0.5), row("EMA", 1_000, 3.0)],
            ["SMA", "EMA"],
            expected_sizes=[1_000],
        )
        self.assertTrue(result["coverage_pass"])
        self.assertFalse(result["speed_pass"])
        self.assertTrue(result["aggregate_speed_pass"])
        self.assertAlmostEqual(result["aggregate_geomean_finkit_speedup"], 1.2247448714)

    def test_aggregate_gate_rejects_geomean_at_or_below_floor(self) -> None:
        result = evaluate_aggregate_performance_rows(
            [row("SMA", 1_000, 0.5), row("EMA", 1_000, 2.0)],
            ["SMA", "EMA"],
            expected_sizes=[1_000],
        )
        self.assertFalse(result["aggregate_speed_pass"])

    def test_aggregate_gate_still_rejects_invalid_measurements_and_coverage(self) -> None:
        invalid = evaluate_aggregate_performance_rows(
            [row("SMA", 1_000, float("inf"))], ["SMA"]
        )
        missing = evaluate_aggregate_performance_rows(
            [row("SMA", 1_000, 2.0)], ["SMA", "EMA"], expected_sizes=[1_000]
        )
        self.assertFalse(invalid["aggregate_speed_pass"])
        self.assertFalse(missing["coverage_pass"])


class MultiRoundStrictGateTests(unittest.TestCase):
    def test_slow_formula_and_primitive_indicator_cases_both_block(self) -> None:
        rounds = [
            {
                "environment": {"cpu": "fixture"},
                "rows": [
                    {
                        "kind": "formula",
                        "name": "ATR14",
                        "n": 1_000,
                        "finkit_speedup_x": 0.8,
                        "finkit_us": 2.0,
                        "talib_us": 1.6,
                        "parity": True,
                    },
                    {
                        "kind": "indicator",
                        "name": "AD",
                        "n": 1_000,
                        "finkit_speedup_x": 0.7,
                        "finkit_us": 3.0,
                        "talib_us": 2.1,
                        "parity": True,
                    },
                ],
            }
            for _ in range(3)
        ]

        result = summarize(rounds)

        self.assertEqual(
            [(row["kind"], row["name"]) for row in result["strict_median_slow_observations"]],
            [("formula", "ATR14"), ("indicator", "AD")],
        )
        self.assertEqual(result["non_blocking_median_slow_observations"], [])
        self.assertIn("AD", render_markdown(result))


if __name__ == "__main__":
    unittest.main()
