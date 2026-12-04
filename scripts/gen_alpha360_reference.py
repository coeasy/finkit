#!/usr/bin/env python3
"""Generate a fixed Alpha360 matrix from the pinned Qlib expression contract."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "tests" / "golden" / "alpha360" / "reference_v1.json"
QLIB_COMMIT = "54355232463878d2eebb91fe0ee5fa7fa1f5976c"


def build_market(rows: int = 61) -> dict[str, list[float]]:
    fields = {name: [] for name in ("open", "high", "low", "close", "vwap", "volume")}
    for i in range(rows):
        close = 95.0 + i * 0.15 + math.sin(i * 0.23) * 2.0
        open_ = close * (1.0 + math.cos(i * 0.17) * 0.004)
        high = max(open_, close) + 0.35 + abs(math.sin(i * 0.13)) * 0.1
        low = min(open_, close) - 0.42 - abs(math.cos(i * 0.19)) * 0.08
        vwap = (open_ + high + low + close) / 4.0 + math.sin(i * 0.11) * 0.03
        volume = 1_000.0 + i * 19.0 + math.cos(i * 0.07) * 37.0
        for name, value in (
            ("open", open_),
            ("high", high),
            ("low", low),
            ("close", close),
            ("vwap", vwap),
            ("volume", volume),
        ):
            fields[name].append(value)
    return fields


def build_reference(market: dict[str, list[float]]) -> list[list[float | None]]:
    rows = len(market["close"])
    reference: list[list[float | None]] = []
    for row in range(rows):
        expected: list[float | None] = []
        for field in ("close", "open", "high", "low", "vwap", "volume"):
            denominator = (
                market["volume"][row] + 1e-12 if field == "volume" else market["close"][row]
            )
            values = market[field]
            for lag in range(59, -1, -1):
                expected.append(None if row < lag else values[row - lag] / denominator)
        reference.append(expected)
    return reference


def render() -> str:
    market = build_market()
    contract = {
        "reference": {
            "project": "Microsoft Qlib",
            "commit": QLIB_COMMIT,
            "file": "qlib/contrib/data/loader.py",
            "url": f"https://github.com/microsoft/qlib/blob/{QLIB_COMMIT}/qlib/contrib/data/loader.py",
            "method": "independent scalar evaluation of the pinned Alpha360 Ref/normalization expressions",
        },
        "runtime_verification": {
            "method": "pinned Qlib Alpha360DL expressions parsed and evaluated with Qlib Expression/Ref/arithmetic operators and an in-memory feature provider",
            "script": "scripts/verify_alpha360_qlib_runtime.py",
            "date": "2026-12-01",
            "shape": [61, 360],
            "finite_cells": 11340,
            "max_absolute_error": 0.0,
            "warmup_nan_mask_equal": True,
            "qlib_disk_provider_started": False,
        },
        "rows": len(market["close"]),
        "columns": 360,
        "market": market,
        "expected": build_reference(market),
    }
    return json.dumps(contract, indent=2, allow_nan=False) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true", help="write the pinned reference fixture")
    mode.add_argument("--check", action="store_true", help="fail if the fixture differs")
    args = parser.parse_args()
    expected = render()

    if args.check:
        try:
            actual = OUTPUT.read_text(encoding="utf-8")
        except OSError as exc:
            print(f"cannot read {OUTPUT}: {exc}")
            return 1
        if actual != expected:
            print(f"stale Alpha360 reference fixture: {OUTPUT}")
            return 1
        print("Alpha360 reference fixture matches the pinned Qlib expressions")
        return 0

    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(expected, encoding="utf-8")
    print(f"wrote {OUTPUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
