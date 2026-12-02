"""Measure factor-library cold/warm latency and peak resident memory.

Each workload runs in a fresh child process so one catalog's allocator high
water mark cannot contaminate the next. The RSS sampler continues while native
Rust kernels run with the Python GIL released.

Run from the repository root with the release virtualenv:
    python scripts/benchmark_factor_library_memory.py
"""

from __future__ import annotations

import argparse
import gc
import hashlib
import json
import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import Any, Callable

import numpy as np
import psutil


ROOT = Path(__file__).resolve().parents[1]
ADV_WINDOWS = (5, 10, 15, 20, 30, 40, 50, 60, 81, 120, 150, 180, 200, 240, 250, 252)
FEATURE_ROWS = (1_000, 10_000, 100_000)
PANEL_SHAPES = ((250, 16), (1_000, 50), (2_000, 50))


def make_panel(rows: int, cols: int) -> tuple[list[int], list[str], dict[str, np.ndarray]]:
    """Build deterministic, non-degenerate OHLCV, benchmark and group fields."""
    t = np.arange(rows, dtype=np.float64)[:, None]
    s = np.arange(cols, dtype=np.float64)[None, :]
    phase = t * 0.073 + s * 1.17
    close = 100.0 + t * 0.01 + np.sin(phase) * 2.0 + np.sin(t * 0.37 + s * 1.91) * 0.8
    open_ = close * (1.0 + 0.007 * np.cos(t * 0.097 + s * 2.3))
    high = np.maximum(open_, close) * 1.012
    low = np.minimum(open_, close) * 0.988
    volume = 5_000.0 + (np.cos(t * 0.17 + s * 0.83) + 1.0) * 15_000.0 + s * 37.0
    vwap = (open_ + high + low + close) * 0.25
    dollar_volume = close * volume

    returns = np.zeros_like(close)
    if rows > 1:
        returns[1:] = close[1:] / close[:-1] - 1.0

    fields: dict[str, np.ndarray] = {
        "open": np.ascontiguousarray(open_),
        "high": np.ascontiguousarray(high),
        "low": np.ascontiguousarray(low),
        "close": np.ascontiguousarray(close),
        "volume": np.ascontiguousarray(volume),
        "vwap": np.ascontiguousarray(vwap),
        "amount": np.ascontiguousarray(vwap * volume),
        "dollar_volume": np.ascontiguousarray(dollar_volume),
        "returns": np.ascontiguousarray(returns),
        "ret": np.ascontiguousarray(returns),
        "index_open": np.broadcast_to(4_000.0 + t * 0.1 - 0.2, (rows, cols)).copy(),
        "index_close": np.broadcast_to(4_000.0 + t * 0.1 + np.sin(t * 0.03), (rows, cols)).copy(),
        "mkt": np.broadcast_to(np.sin(t * 0.03) * 0.01, (rows, cols)).copy(),
        "smb": np.ascontiguousarray(np.cos(phase) * 0.003),
        "hml": np.ascontiguousarray(np.sin(phase * 0.9) * 0.004),
        "cap": np.broadcast_to(1.0e8 + s * 1.0e6 + t * 1.0e4, (rows, cols)).copy(),
    }

    for group_name, divisor in (
        ("sector", 5),
        ("industry", 11),
        ("subindustry", 23),
        ("indclass_sector", 5),
        ("indclass_industry", 11),
        ("indclass_subindustry", 23),
        ("indclass.sector", 5),
        ("indclass.industry", 11),
        ("indclass.subindustry", 23),
    ):
        fields[group_name] = np.broadcast_to((np.arange(cols) % divisor)[None, :], (rows, cols)).astype(np.float64)

    prefix = np.vstack((np.zeros((1, cols), dtype=np.float64), np.cumsum(dollar_volume, axis=0)))
    for window in ADV_WINDOWS:
        result = np.full((rows, cols), np.nan, dtype=np.float64)
        if rows >= window:
            result[window - 1 :] = (prefix[window:] - prefix[:-window]) / window
        fields[f"adv{window}"] = result
    fields["adv"] = fields["adv20"]

    timestamps = list(range(rows))
    symbols = [f"S{i:04}" for i in range(cols)]
    return timestamps, symbols, fields


def make_series(rows: int) -> dict[str, np.ndarray]:
    timestamps, _, fields = make_panel(rows, 1)
    del timestamps
    return {name: np.ascontiguousarray(values[:, 0]) for name, values in fields.items()}


def output_size(value: Any) -> tuple[int, int]:
    if isinstance(value, dict):
        arrays = [np.asarray(item) for item in value.values()]
        return len(arrays), sum(int(array.nbytes) for array in arrays)
    array = np.asarray(value)
    if array.ndim >= 2:
        return int(array.shape[-1]), int(array.nbytes)
    return 1, int(array.nbytes)


def measure_call(call: Callable[[], Any]) -> tuple[Any, dict[str, float]]:
    process = psutil.Process()
    baseline = process.memory_info().rss
    peak = baseline
    stop = threading.Event()

    def sample() -> None:
        nonlocal peak
        while not stop.wait(0.001):
            try:
                peak = max(peak, process.memory_info().rss)
            except psutil.Error:
                return

    sampler = threading.Thread(target=sample, name="rss-sampler", daemon=True)
    sampler.start()
    started = time.perf_counter()
    result = call()
    elapsed_ms = (time.perf_counter() - started) * 1_000.0
    current = process.memory_info().rss
    peak = max(peak, current)
    stop.set()
    sampler.join()
    return result, {
        "elapsed_ms": elapsed_ms,
        "baseline_rss_mib": baseline / (1024.0 * 1024.0),
        "peak_rss_mib": peak / (1024.0 * 1024.0),
        "peak_increment_mib": max(0.0, peak - baseline) / (1024.0 * 1024.0),
        "rss_after_call_mib": current / (1024.0 * 1024.0),
    }


def worker(library_name: str, rows: int, cols: int) -> dict[str, Any]:
    import finkit

    if library_name in {"alpha158_features", "alpha360_features"}:
        market = make_series(rows)
        feature_name = library_name.removesuffix("_features")
        feature_set = finkit.feature_set(feature_name)
        call = lambda: feature_set.evaluate(
            open=market["open"],
            high=market["high"],
            low=market["low"],
            close=market["close"],
            vwap=market["vwap"],
            volume=market["volume"],
        )
        expected_outputs = len(feature_set)
        input_shape = [rows, 1]
    elif library_name == "alpha158_library":
        market = make_series(rows)
        library = finkit.factor_library("alpha158")
        series = {
            name: market[name]
            for name in ("open", "high", "low", "close", "volume", "vwap")
        }
        call = lambda: library.evaluate_all(**series)
        expected_outputs = len(library)
        input_shape = [rows]
    else:
        timestamps, symbols, fields = make_panel(rows, cols)
        library = finkit.factor_library(library_name)
        dependencies = {
            dependency.upper()
            for name in library.names()
            for dependency in library.dependencies(name)
        }
        available = {name.upper() for name in fields}
        derivable = {
            "RET",
            "RETURNS",
            "AMOUNT",
            "VWAP",
            "SEQUENCE",
            "HD",
            "LD",
            "TR",
            "DTM",
            "DBM",
        }
        derivable.update(
            dependency
            for dependency in dependencies
            if dependency.startswith("ADV") and dependency[3:].isdigit()
        )
        absent = sorted(dependencies - available - derivable)
        if absent:
            raise RuntimeError(f"benchmark input fields are missing: {absent}")
        call = lambda: library.evaluate_panel_all(timestamps, symbols, fields)
        expected_outputs = len(library)
        input_shape = [rows, cols]

    result, cold = measure_call(call)
    cold_outputs, output_bytes = output_size(result)
    del result
    gc.collect()
    result, warm = measure_call(call)
    warm_outputs, warm_bytes = output_size(result)
    if cold_outputs != expected_outputs or warm_outputs != expected_outputs:
        raise RuntimeError(
            f"{library_name} returned {cold_outputs}/{warm_outputs} outputs; "
            f"expected {expected_outputs}"
        )
    if output_bytes != warm_bytes:
        raise RuntimeError(f"{library_name} output size changed between runs")

    return {
        "library": library_name,
        "input_shape": input_shape,
        "output_shape": (
            [rows, cols, expected_outputs]
            if library_name == "gtja_alpha191"
            else [rows, expected_outputs]
        ),
        "factor_count": expected_outputs,
        "output_bytes": output_bytes,
        "output_mib": output_bytes / (1024.0 * 1024.0),
        "cold": cold,
        "warm": warm,
    }


def get_source_revision() -> str | None:
    try:
        return subprocess.run(
            ["git", "rev-parse", "HEAD"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return None


def get_worktree_dirty() -> bool | None:
    try:
        status = subprocess.run(
            ["git", "status", "--porcelain"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        ).stdout
        return bool(status.strip())
    except (OSError, subprocess.CalledProcessError):
        return None


def get_native_extension_identity() -> dict[str, str | None]:
    import finkit

    native = getattr(finkit, "_native", None)
    native_path = getattr(native, "__file__", None)
    digest = None
    if native_path:
        try:
            digest = hashlib.sha256(Path(native_path).read_bytes()).hexdigest()
        except OSError:
            pass
    return {"path": native_path, "sha256": digest}


def run_parent(output_path: Path) -> dict[str, Any]:
    workloads: list[tuple[str, int, int]] = []
    for name in ("alpha158_features", "alpha360_features", "alpha158_library"):
        workloads.extend((name, rows, 1) for rows in FEATURE_ROWS)
    for name in ("gtja_alpha191",):
        workloads.extend((name, rows, cols) for rows, cols in PANEL_SHAPES)

    reports = []
    for library, rows, cols in workloads:
        command = [
            sys.executable,
            str(Path(__file__).resolve()),
            "--worker",
            library,
            str(rows),
            str(cols),
        ]
        completed = subprocess.run(
            command,
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
            timeout=900,
        )
        report = json.loads(completed.stdout.splitlines()[-1])
        reports.append(report)
        print(
            f"{library:20s} input={report['input_shape']} output={report['output_shape']} "
            f"factors={report['factor_count']:3d} "
            f"out={report['output_mib']:8.1f} MiB "
            f"cold={report['cold']['elapsed_ms']:9.1f} ms "
            f"cold_peak=+{report['cold']['peak_increment_mib']:8.1f} MiB "
            f"warm={report['warm']['elapsed_ms']:9.1f} ms "
            f"warm_peak=+{report['warm']['peak_increment_mib']:8.1f} MiB"
        )

    document = {
        "schema": "finkit.factor_library_memory_benchmark/v1",
        "source_revision": get_source_revision(),
        "source_worktree_dirty": get_worktree_dirty(),
        "python": sys.version,
        "platform": sys.platform,
        "native_extension": get_native_extension_identity(),
        "method": "Fresh child process per workload; RSS sampled every 1ms across cold and warm native calls.",
        "reports": reports,
    }
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    print(f"saved {output_path.relative_to(ROOT)}")
    return document


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output",
        type=Path,
        default=ROOT / "dist" / "bench" / "factor-library-memory-2026-11-27.json",
    )
    parser.add_argument("--worker", nargs=3, metavar=("LIBRARY", "ROWS", "COLS"))
    args = parser.parse_args()
    if args.worker:
        args.worker = (args.worker[0], int(args.worker[1]), int(args.worker[2]))
    elif not args.output.is_absolute():
        args.output = ROOT / args.output
    return args


def main() -> int:
    args = parse_args()
    if args.worker:
        print(json.dumps(worker(*args.worker), separators=(",", ":")))
    else:
        run_parent(args.output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
