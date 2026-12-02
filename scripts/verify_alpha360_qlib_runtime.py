#!/usr/bin/env python3
"""Verify Alpha360 against the pinned Qlib expression runtime.

This executes Qlib's pinned Alpha360DL configuration, expression parser,
Expression.load, Ref, and NumPy pair operators against an in-memory feature
provider. A small Series adapter replaces pandas because this Alpha360 contract
only needs indexed storage and shift. It does not start Qlib's disk data provider.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import math
import pathlib
import re
import subprocess
import sys
import types

import numpy as np

REPO = pathlib.Path(__file__).resolve().parents[1]
QLIB_COMMIT = "54355232463878d2eebb91fe0ee5fa7fa1f5976c"
REFERENCE = REPO / "tests" / "golden" / "alpha360" / "reference_v1.json"


class _ILoc:
    def __init__(self, series):
        self.series = series

    def __getitem__(self, index):
        return self.series.values[index]


class _Series:
    """Minimal indexed container for Qlib's Ref and pair operators."""

    __array_priority__ = 1000

    def __init__(self, values, index=None, name=None):
        if np.isscalar(values):
            values = np.full(len(index), values, dtype=float)
        self.values = np.asarray(values, dtype=float)
        self.index = list(range(len(self.values))) if index is None else list(index)
        self.name = name
        self.iloc = _ILoc(self)

    @property
    def empty(self):
        return len(self.values) == 0

    def shift(self, periods=1):
        output = np.full(len(self.values), np.nan)
        if periods == 0:
            output[:] = self.values
        elif periods > 0 and periods < len(output):
            output[periods:] = self.values[:-periods]
        elif periods < 0 and -periods < len(output):
            output[:periods] = self.values[-periods:]
        return _Series(output, self.index, self.name)

    def __array__(self, dtype=None, copy=None):
        return np.asarray(self.values, dtype=dtype)

    def __array_ufunc__(self, ufunc, method, *inputs, **kwargs):
        values = [value.values if isinstance(value, _Series) else value for value in inputs]
        result = getattr(ufunc, method)(*values, **kwargs)
        if isinstance(result, tuple):
            return tuple(
                _Series(value, self.index) if isinstance(value, np.ndarray) and value.ndim else value
                for value in result
            )
        return _Series(result, self.index) if isinstance(result, np.ndarray) and result.ndim else result

    def __len__(self):
        return len(self.values)


def _install_qlib_compatibility_modules(qlib_path: pathlib.Path):
    """Load the pinned Qlib modules while replacing unrelated provider dependencies."""
    qlib = types.ModuleType("qlib")
    qlib.__path__ = [str(qlib_path)]
    sys.modules["qlib"] = qlib

    pandas = types.ModuleType("pandas")
    pandas.Series = _Series
    pandas.DataFrame = type("DataFrame", (), {})
    sys.modules["pandas"] = pandas

    scipy = types.ModuleType("scipy")
    stats = types.ModuleType("scipy.stats")
    stats.percentileofscore = lambda *args, **kwargs: 0.0
    scipy.stats = stats
    sys.modules["scipy"] = scipy
    sys.modules["scipy.stats"] = stats

    log = types.ModuleType("qlib.log")

    class Logger:
        def debug(self, *args, **kwargs):
            pass

        def warning(self, *args, **kwargs):
            pass

        info = debug

    log.get_module_logger = lambda *args, **kwargs: Logger()
    sys.modules["qlib.log"] = log

    utils = types.ModuleType("qlib.utils")

    def parse_field(expression):
        expression = re.sub(
            r"\$([A-Za-z_]\w*)",
            lambda match: 'Feature("' + match.group(1) + '")',
            expression,
        )
        return re.sub(
            r"(?<![.\w])([A-Za-z_]\w*)\s*\(",
            lambda match: "Operators." + match.group(1) + "(",
            expression,
        )

    utils.parse_field = parse_field
    utils.get_callable_kwargs = lambda config: (config, {})
    sys.modules["qlib.utils"] = utils

    migration = types.ModuleType("qlib.utils.mod")
    migration.CONFIG_MIGRATION_GUIDE = "pinned Qlib parser"
    sys.modules["qlib.utils.mod"] = migration

    data = types.ModuleType("qlib.data")
    data.__path__ = [str(qlib_path / "data")]
    sys.modules["qlib.data"] = data

    cache = types.ModuleType("qlib.data.cache")
    cache.H = {"f": {}}
    sys.modules["qlib.data.cache"] = cache

    libs = types.ModuleType("qlib.data._libs")
    libs.__path__ = []
    sys.modules["qlib.data._libs"] = libs

    rolling = types.ModuleType("qlib.data._libs.rolling")
    expanding = types.ModuleType("qlib.data._libs.expanding")
    for name in ("rolling_slope", "rolling_rsquare", "rolling_resi"):
        setattr(rolling, name, lambda *args, **kwargs: None)
    for name in ("expanding_slope", "expanding_rsquare", "expanding_resi"):
        setattr(expanding, name, lambda *args, **kwargs: None)
    sys.modules[rolling.__name__] = rolling
    sys.modules[expanding.__name__] = expanding


def _load_alpha360_config(qlib_path: pathlib.Path):
    dataset_loader = types.ModuleType("qlib.data.dataset.loader")

    class QlibDataLoader:
        pass

    dataset_loader.QlibDataLoader = QlibDataLoader
    sys.modules[dataset_loader.__name__] = dataset_loader
    loader_path = qlib_path / "contrib" / "data" / "loader.py"
    scope = {"__name__": "qlib.contrib.data.loader", "QlibDataLoader": QlibDataLoader}
    exec(compile(loader_path.read_text(encoding="utf-8"), str(loader_path), "exec"), scope)
    return scope["Alpha360DL"].get_feature_config()


def _market():
    fields = {name: [] for name in ("open", "high", "low", "close", "vwap", "volume")}
    for index in range(61):
        close = 95.0 + index * 0.15 + math.sin(index * 0.23) * 2.0
        open_ = close * (1.0 + math.cos(index * 0.17) * 0.004)
        high = max(open_, close) + 0.35 + abs(math.sin(index * 0.13)) * 0.1
        low = min(open_, close) - 0.42 - abs(math.cos(index * 0.19)) * 0.08
        vwap = (open_ + high + low + close) / 4.0 + math.sin(index * 0.11) * 0.03
        volume = 1_000.0 + index * 19.0 + math.cos(index * 0.07) * 37.0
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--qlib-source", type=pathlib.Path, required=True)
    args = parser.parse_args()
    qlib_root = args.qlib_source.resolve()
    qlib_path = qlib_root / "qlib"
    loader_path = qlib_path / "contrib" / "data" / "loader.py"
    if not loader_path.is_file():
        parser.error(f"Qlib source tree is missing {loader_path}")
    try:
        commit = subprocess.check_output(
            ["git", "-C", str(qlib_root), "rev-parse", "HEAD"], text=True
        ).strip()
    except (OSError, subprocess.CalledProcessError):
        parser.error("--qlib-source must be a Git checkout")
    if commit != QLIB_COMMIT:
        parser.error(f"expected Qlib {QLIB_COMMIT}, got {commit}")

    _install_qlib_compatibility_modules(qlib_path)
    from qlib.data import base, ops

    ops.Operators.register(ops.OpsList)
    market = _market()

    def load_memory_feature(self, instrument, start_index, end_index, *extra):
        return _Series(market[self._name], index=range(len(market[self._name])))

    base.Feature._load_internal = load_memory_feature

    parser_spec = importlib.util.spec_from_file_location(
        "qlib.data.expression_parser", qlib_path / "data" / "expression_parser.py"
    )
    expression_parser = importlib.util.module_from_spec(parser_spec)
    sys.modules[parser_spec.name] = expression_parser
    parser_spec.loader.exec_module(expression_parser)

    expressions, names = _load_alpha360_config(qlib_path)
    if len(expressions) != 360 or len(names) != 360:
        raise AssertionError(f"pinned Alpha360 config returned {len(expressions)} expressions")

    actual = np.empty((61, 360), dtype=float)
    for column, source in enumerate(expressions):
        expression = expression_parser.parse_expression(source)
        actual[:, column] = np.asarray(
            expression.load("TEST", 0, 60, "day"), dtype=float
        )

    contract = json.loads(REFERENCE.read_text(encoding="utf-8"))
    expected = np.array(
        [[np.nan if value is None else value for value in row] for row in contract["expected"]],
        dtype=float,
    )
    if actual.shape != expected.shape:
        raise AssertionError(f"shape mismatch: Qlib={actual.shape}, fixture={expected.shape}")
    if not np.array_equal(np.isnan(actual), np.isnan(expected)):
        raise AssertionError("Qlib and fixture warm-up NaN masks differ")
    finite = np.isfinite(expected)
    max_abs = float(np.max(np.abs(actual[finite] - expected[finite])))
    if not np.allclose(actual[finite], expected[finite], rtol=2e-15, atol=2e-15):
        raise AssertionError(f"Qlib expression output differs; max_abs_error={max_abs:.17g}")
    print(
        f"Qlib {commit}: 360 expressions, shape={actual.shape}, "
        f"finite_cells={int(finite.sum())}, max_abs_error={max_abs:.1f}, "
        "warmup_nan_mask=equal"
    )
    print(f"first_names={names[:3]} last_names={names[-3:]}")


if __name__ == "__main__":
    main()
