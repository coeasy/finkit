"""Independent NumPy reference evaluator for the formula-library goldens.

This intentionally does not call Finkit's parser, evaluator, or rolling
kernels. It implements the small expression dialect used by the GTJA191
manifest, then evaluates those published expression records against a
deterministic multi-asset panel.
"""

from __future__ import annotations

import math
import re
from pathlib import Path

import numpy as np


_TOKEN = re.compile(
    r"\s*(?:(?P<number>(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)"
    r"|(?P<identifier>[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)"
    r"|(?P<operator>>=|<=|==|!=|<>|&&|\|\||[()+\-*/%^?:,<>=!]))"
)


class _Parser:
    _precedence = {
        "OR": 1,
        "||": 1,
        "XOR": 2,
        "AND": 3,
        "&&": 3,
        "=": 4,
        "==": 4,
        "!=": 4,
        "<>": 4,
        "<": 4,
        "<=": 4,
        ">": 4,
        ">=": 4,
        "+": 5,
        "-": 5,
        "*": 6,
        "/": 6,
        "%": 6,
        "^": 7,
    }

    def __init__(self, text: str):
        text = text.strip()
        self.tokens = []
        offset = 0
        while offset < len(text):
            match = _TOKEN.match(text, offset)
            if match is None:
                raise ValueError(f"unexpected character at {offset}: {text[offset:offset + 20]!r}")
            offset = match.end()
            kind = "number" if match.group("number") else "identifier" if match.group("identifier") else "operator"
            self.tokens.append((kind, match.group(kind)))
        self.position = 0

    def _peek(self):
        return self.tokens[self.position] if self.position < len(self.tokens) else ("eof", "")

    def _take(self, expected=None):
        token = self._peek()
        if expected is not None and token[1] != expected:
            raise ValueError(f"expected {expected!r}, got {token[1]!r}")
        self.position += 1
        return token

    def parse(self):
        node = self._expression(0)
        if self._peek()[0] != "eof":
            raise ValueError(f"trailing token: {self._peek()[1]!r}")
        return node

    def _expression(self, minimum):
        kind, value = self._take()
        if kind == "number":
            left = ("number", float(value))
        elif kind == "operator" and value in ("-", "+", "!"):
            left = ("unary", value, self._expression(7))
        elif kind == "operator" and value == "(":
            left = self._expression(0)
            self._take(")")
        elif kind == "identifier":
            if self._peek()[1] == "(":
                self._take("(")
                arguments = []
                if self._peek()[1] != ")":
                    while True:
                        arguments.append(self._expression(0))
                        if self._peek()[1] != ",":
                            break
                        self._take(",")
                self._take(")")
                left = ("call", value.upper(), arguments)
            else:
                left = ("variable", value.upper())
        else:
            raise ValueError(f"unexpected token: {kind} {value!r}")

        while True:
            next_kind, operator = self._peek()
            upper = operator.upper()
            if next_kind == "operator" and operator == "?" and minimum <= 0:
                self._take("?")
                yes = self._expression(0)
                self._take(":")
                no = self._expression(0)
                left = ("conditional", left, yes, no)
                continue
            if next_kind != "operator" and not (next_kind == "identifier" and upper in self._precedence):
                break
            precedence = self._precedence.get(upper)
            if precedence is None or precedence < minimum:
                break
            self._take()
            right_minimum = precedence if upper == "^" else precedence + 1
            right = self._expression(right_minimum)
            left = ("binary", upper, left, right)
        return left


def _panel_market(rows=520, columns=8):
    time = np.arange(rows, dtype=np.float64)[:, None]
    symbol = np.arange(columns, dtype=np.float64)[None, :]
    phase = time * 0.073 + symbol * 1.17
    noise = np.mod(
        np.sin((time + 1.0) * (symbol + 3.0) * 12.9898
               + np.sin(time * 78.233 + symbol * 3.0 * 4.17) * 37.719)
        * 43_758.5453,
        1.0,
    )
    volume_noise = np.mod(
        np.sin((time + 1.0) * (symbol + 7.0) * 12.9898
               + np.sin(time * 78.233 + symbol * 7.0 * 4.17) * 37.719)
        * 43_758.5453,
        1.0,
    )
    close = 100.0 + time * 0.01 + np.sin(phase) * 2.0 + noise * 10.0
    open_noise = np.mod(
        np.sin((time + 1.0) * (symbol + 13.0) * 12.9898
               + np.sin(time * 78.233 + symbol * 13.0 * 4.17) * 37.719)
        * 43_758.5453,
        1.0,
    )
    high_noise = np.mod(np.sin((time + 4.0) * (symbol + 19.0) * 17.17) * 31_337.0, 1.0)
    low_noise = np.mod(np.sin((time + 7.0) * (symbol + 23.0) * 13.71) * 27_119.0, 1.0)
    vwap_noise = np.mod(np.sin((time + 9.0) * (symbol + 29.0) * 11.31) * 19_337.0, 1.0)
    open_ = close + (open_noise - 0.5) * 3.0
    high = np.maximum(open_, close) + 0.4 + high_noise
    low = np.minimum(open_, close) - 0.4 - low_noise
    volume = 5_000.0 + volume_noise * 30_000.0
    vwap = (open_ + high + low + close) * 0.25 + (vwap_noise - 0.5) * 0.5
    index_close = np.broadcast_to(
        2_500.0 + time * 0.1 + np.sin(time * 0.04) * 10.0, (rows, columns)
    ).copy()
    index_open = index_close * (1.0 + 0.002 * np.cos(time * 0.1))
    fields = {
        "OPEN": np.ascontiguousarray(open_), "HIGH": np.ascontiguousarray(high),
        "LOW": np.ascontiguousarray(low), "CLOSE": np.ascontiguousarray(close),
        "VOLUME": np.ascontiguousarray(volume), "VWAP": np.ascontiguousarray(vwap),
        "CAP": np.ascontiguousarray(close * (1_000_000.0 + symbol * 175_000.0 + time * 31.0)),
        "SECTOR": np.broadcast_to(symbol % 2, (rows, columns)).copy(),
        "INDUSTRY": np.broadcast_to(symbol % 4, (rows, columns)).copy(),
        "SUBINDUSTRY": np.broadcast_to(symbol, (rows, columns)).copy(),
        "INDEX_OPEN": np.ascontiguousarray(index_open),
        "INDEX_CLOSE": np.ascontiguousarray(index_close),
        "MKT": np.ascontiguousarray(0.001 * np.sin(phase * 0.7)),
        "SMB": np.ascontiguousarray(0.002 * np.cos(phase * 1.1)),
        "HML": np.ascontiguousarray(0.0015 * np.sin(phase * 0.9)),
    }
    return np.arange(rows, dtype=np.int64), [f"S{i:02}" for i in range(columns)], fields


def _period(value):
    array = np.asarray(value)
    scalar = float(array.flat[0])
    if not math.isfinite(scalar) or scalar < 1:
        raise ValueError(f"invalid rolling period {scalar}")
    return int(scalar)


def _rolling(values, period, reducer):
    values = np.asarray(values, dtype=np.float64)
    rows, columns = values.shape
    output = np.full((rows, columns), np.nan)
    for end in range(period - 1, rows):
        window = values[end - period + 1 : end + 1]
        valid = np.isfinite(window).all(axis=0)
        if not valid.any():
            continue
        output[end, valid] = reducer(window[:, valid])
    return output


def _rank_rows(values):
    values = np.asarray(values, dtype=np.float64)
    output = np.full(values.shape, np.nan)
    for row_index, row in enumerate(values):
        valid = np.flatnonzero(np.isfinite(row))
        if not valid.size:
            continue
        order = valid[np.argsort(row[valid], kind="stable")]
        ranks = np.empty(order.size, dtype=np.float64)
        start = 0
        while start < order.size:
            end = start + 1
            anchor = row[order[start]]
            while (
                end < order.size
                and abs(row[order[end]] - anchor)
                <= 64.0 * np.finfo(np.float64).eps * max(abs(anchor), abs(row[order[end]]), 1.0)
            ):
                end += 1
            ranks[start:end] = (start + 1 + end) / 2.0
            start = end
        output[row_index, order] = 0.5 if order.size == 1 else (ranks - 1.0) / (order.size - 1)
    return output


def _rolling_rank(values, period):
    values = np.asarray(values, dtype=np.float64)
    rows, columns = values.shape
    output = np.full((rows, columns), np.nan)
    for end in range(period - 1, rows):
        window = values[end - period + 1 : end + 1]
        valid = np.isfinite(window).all(axis=0)
        for col in np.flatnonzero(valid):
            sample = window[:, col]
            ordered = np.sort(sample, kind="stable")
            target_index = int(np.flatnonzero(ordered == sample[-1])[0])
            start = 0
            while start < period:
                anchor = ordered[start]
                tolerance = 64.0 * np.finfo(np.float64).eps * max(1.0, abs(anchor))
                stop = start + 1
                while stop < period and abs(ordered[stop] - anchor) <= tolerance:
                    stop += 1
                if target_index < stop:
                    output[end, col] = (start + 1 + stop) / (2.0 * period)
                    break
                start = stop
    return output


def _rolling_legacy_rank(values, period):
    """Reference RANK(x, N), whose single-series contract reports 0..100."""
    values = np.asarray(values, dtype=np.float64)
    rows, columns = values.shape
    output = np.full((rows, columns), np.nan)
    for end in range(period - 1, rows):
        start = end + 1 - period
        for col in range(columns):
            current = values[end, col]
            if np.isnan(current):
                continue
            window = values[start : end + 1, col]
            window = window[~np.isnan(window)]
            if window.size:
                below = np.count_nonzero(window < current)
                output[end, col] = below / max(window.size - 1, 1) * 100.0
    return output


def _rolling_extreme(values, period, maximum):
    values = np.asarray(values, dtype=np.float64)
    rows, columns = values.shape
    output = np.full((rows, columns), np.nan)
    first_valid = [
        np.flatnonzero(np.isfinite(values[:, col]))[0]
        if np.isfinite(values[:, col]).any()
        else rows
        for col in range(columns)
    ]
    for end in range(rows):
        start = max(0, end + 1 - period)
        window = values[start : end + 1]
        for col in range(columns):
            if end < first_valid[col] + period - 1:
                continue
            finite = window[np.isfinite(window[:, col]), col]
            if finite.size:
                output[end, col] = finite.max() if maximum else finite.min()
    return output


def _bars_since(values, period, maximum):
    values = np.asarray(values, dtype=np.float64)
    rows, columns = values.shape
    output = np.full((rows, columns), np.nan)
    for end in range(rows):
        start = max(0, end + 1 - period)
        for col in range(columns):
            window = values[start : end + 1, col]
            finite = np.flatnonzero(np.isfinite(window))
            if finite.size:
                extreme = np.nanmax(window) if maximum else np.nanmin(window)
                # HHVBARS/LLVBARS preserve the earliest tie.
                index = finite[np.flatnonzero(window[finite] == extreme)[0]]
                output[end, col] = end - (start + index)
    return output


def _ts_arg(values, period, maximum):
    values = np.asarray(values, dtype=np.float64)
    rows, columns = values.shape
    output = np.full((rows, columns), np.nan)
    for end in range(rows):
        start = max(0, end + 1 - period)
        for col in range(columns):
            window = values[start : end + 1, col]
            finite = np.flatnonzero(np.isfinite(window))
            if finite.size:
                extreme = np.nanmax(window) if maximum else np.nanmin(window)
                # Formulaic TS_ArgMax/Min keep the newest tie.
                tolerance = 64.0 * np.finfo(np.float64).eps * max(1.0, abs(extreme))
                if maximum:
                    tied = finite[window[finite] >= extreme - tolerance]
                else:
                    tied = finite[window[finite] <= extreme + tolerance]
                index = tied[-1]
                output[end, col] = index
    return output


def _decay(values, period):
    weights = np.arange(1.0, period + 1.0)
    return _rolling(values, period, lambda window: (window * weights[:, None]).sum(axis=0) / weights.sum())


def _sma(values, period, weight):
    values = np.asarray(values, dtype=np.float64)
    output = np.full(values.shape, np.nan)
    previous = np.full(values.shape[1], np.nan)
    for row in range(values.shape[0]):
        current = values[row]
        valid = np.isfinite(current)
        first = valid & ~np.isfinite(previous)
        output[row, first] = current[first]
        continuing = valid & np.isfinite(previous)
        output[row, continuing] = (
            weight * current[continuing] + (period - weight) * previous[continuing]
        ) / period
        previous[valid] = output[row, valid]
    return output


def _derive(fields):
    values = {name.upper(): np.asarray(data, dtype=np.float64) for name, data in fields.items()}
    close = values["CLOSE"]
    rows, columns = close.shape
    returns = np.full_like(close, np.nan)
    returns[1:] = close[1:] / close[:-1] - 1.0
    values.update({"RET": returns, "RETURNS": returns})
    explicit_amount = values.get("AMOUNT", values.get("DOLLAR_VOLUME"))
    if explicit_amount is None:
        # Panel AMOUNT/DOLLAR_VOLUME prefer VWAP when present, whereas the ADV
        # fallback specifically uses CLOSE * VOLUME. These are separate
        # contracts in the panel resolver.
        amount = values.get("VWAP", close) * values["VOLUME"]
        adv_amount = close * values["VOLUME"]
    else:
        amount = explicit_amount
        adv_amount = explicit_amount
    values.update({"AMOUNT": amount, "DOLLAR_VOLUME": amount, "ADV_BASE": adv_amount})
    # The formula catalogs request a finite set of periods, populated lazily by
    # the variable resolver below. Resolve them all here for a simple oracle.
    for period in (5, 10, 15, 20, 30, 40, 60, 81):
        values[f"ADV{period}"] = _rolling(adv_amount, period, lambda window: np.mean(window, axis=0))
    sequence = np.broadcast_to(np.arange(1.0, rows + 1)[:, None], (rows, columns)).copy()
    values["SEQUENCE"] = sequence
    high = values.get("HIGH", np.full_like(close, np.nan))
    low = values.get("LOW", np.full_like(close, np.nan))
    open_ = values.get("OPEN", np.full_like(close, np.nan))
    values["HD"] = np.vstack([np.full((1, columns), np.nan), np.diff(high, axis=0)])
    values["LD"] = np.vstack([np.full((1, columns), np.nan), -np.diff(low, axis=0)])
    previous_close = np.vstack([np.full((1, columns), np.nan), close[:-1]])
    values["TR"] = np.maximum.reduce([high - low, np.abs(high - previous_close), np.abs(low - previous_close)])
    values["TR"][0] = np.nan
    previous_open = np.vstack([open_[:1], open_[:-1]])
    previous_high = np.vstack([high[:1], high[:-1]])
    previous_low = np.vstack([low[:1], low[:-1]])
    values["DTM"] = np.where((open_ > previous_open) & (sequence > 1), np.maximum(high - open_, open_ - previous_open), np.where(sequence > 1, 0.0, np.nan))
    values["DBM"] = np.where((open_ < previous_open) & (sequence > 1), np.maximum(open_ - low, previous_open - open_), np.where(sequence > 1, 0.0, np.nan))
    return values


def _as_panel(value, shape):
    array = np.asarray(value, dtype=np.float64)
    if array.ndim == 0:
        return np.full(shape, float(array))
    return np.broadcast_to(array, shape)


def evaluate(expression, fields):
    """Evaluate one formula over a deterministic ``time × asset`` panel."""
    variables = _derive(fields)
    shape = next(iter(variables.values())).shape
    tree = _Parser(expression).parse()

    def visit(node):
        kind = node[0]
        if kind == "number":
            return node[1]
        if kind == "variable":
            name = node[1]
            if name.startswith("INDCLASS."):
                name = name.split(".", 1)[1]
            if name.startswith("ADV") and name not in variables and name[3:].isdigit():
                variables[name] = _rolling(
                    variables["ADV_BASE"], int(name[3:]), lambda window: np.mean(window, axis=0)
                )
            if name not in variables:
                raise KeyError(f"unknown reference input {node[1]}")
            return variables[name]
        if kind == "unary":
            value = visit(node[2])
            if node[1] == "-":
                return -value
            if node[1] == "+":
                return value
            return np.equal(value, 0.0).astype(np.float64)
        if kind == "binary":
            op = node[1]
            left, right = visit(node[2]), visit(node[3])
            with np.errstate(all="ignore"):
                if op == "+": return left + right
                if op == "-": return left - right
                if op == "*": return left * right
                if op == "/": return left / right
                if op == "%": return np.fmod(left, right)
                if op == "^": return np.power(left, right)
                if op == ">": return np.greater(left, right).astype(np.float64)
                if op == "<": return np.less(left, right).astype(np.float64)
                if op == ">=": return np.greater_equal(left, right).astype(np.float64)
                if op == "<=": return np.less_equal(left, right).astype(np.float64)
                if op in ("=", "=="): return np.equal(left, right).astype(np.float64)
                if op in ("!=", "<>"): return np.not_equal(left, right).astype(np.float64)
                if op in ("AND", "&&"): return np.logical_and(np.asarray(left) != 0.0, np.asarray(right) != 0.0).astype(np.float64)
                if op in ("OR", "||"): return np.logical_or(np.asarray(left) != 0.0, np.asarray(right) != 0.0).astype(np.float64)
                if op == "XOR": return np.logical_xor(np.asarray(left) != 0.0, np.asarray(right) != 0.0).astype(np.float64)
            raise ValueError(f"unsupported operator {op}")
        if kind == "conditional":
            condition, yes, no = (visit(child) for child in node[1:])
            return np.where(_as_panel(condition, shape) != 0.0, _as_panel(yes, shape), _as_panel(no, shape))
        if kind != "call":
            raise ValueError(f"unsupported node {kind}")
        name, args = node[1], [visit(argument) for argument in node[2]]
        arrays = [_as_panel(arg, shape) for arg in args]
        if name in ("ABS",): return np.abs(arrays[0])
        if name in ("LOG", "LN"):
            with np.errstate(all="ignore"):
                logged = np.log(arrays[0])
            return np.where(arrays[0] > 0.0, logged, np.nan)
        if name == "SIGN": return np.sign(arrays[0])
        if name == "RANK" and len(args) == 2:
            return _rolling_legacy_rank(arrays[0], _period(args[1]))
        if name in ("RANK", "CS_RANK"): return _rank_rows(arrays[0])
        if name in ("SCALE", "CS_SCALE"):
            multiplier = float(np.asarray(args[1]).flat[0]) if len(args) > 1 else 1.0
            denominator = np.nansum(np.abs(arrays[0]), axis=1, keepdims=True)
            return np.divide(arrays[0] * multiplier, denominator, out=np.zeros_like(arrays[0]), where=denominator > np.finfo(float).eps)
        if name in ("INDNEUTRALIZE", "CS_INDNEUTRALIZE"):
            output = np.full(shape, np.nan)
            groups = arrays[1]
            for row in range(shape[0]):
                for group in np.unique(groups[row, np.isfinite(groups[row])].astype(np.int64)):
                    mask = np.isfinite(groups[row]) & (groups[row].astype(np.int64) == group) & np.isfinite(arrays[0][row])
                    if mask.any(): output[row, mask] = arrays[0][row, mask] - arrays[0][row, mask].mean()
            return output
        if name in ("SIGNEDPOWER", "SIGNED_POWER"):
            return np.sign(arrays[0]) * np.power(np.abs(arrays[0]), arrays[1])
        if name in ("DELAY", "REF"):
            period = _period(args[1]); out = np.full(shape, np.nan)
            if period < shape[0]: out[period:] = arrays[0][:-period]
            return out
        if name == "DELTA":
            period = _period(args[1]); out = np.full(shape, np.nan)
            if period < shape[0]: out[period:] = arrays[0][period:] - arrays[0][:-period]
            return out
        if name in ("TS_ARGMAX", "TS_ARGMIN"):
            return _ts_arg(arrays[0], _period(args[1]), name == "TS_ARGMAX")
        if name in ("HIGHDAY", "HHVBARS", "LOWDAY", "LLVBARS"):
            return _bars_since(arrays[0], _period(args[1]), name in ("HIGHDAY", "HHVBARS"))
        if name in ("TS_RANK", "TSRANK", "RANK_PCT"):
            return _rolling_rank(arrays[0], _period(args[1]))
        if name in ("DECAY_LINEAR", "DECAYLINEAR"):
            return _decay(arrays[0], _period(args[1]))
        if name in ("CORRELATION", "CORR", "CORREL", "TS_CORRELATION"):
            period = _period(args[2])
            return _rolling_correlation(arrays[0], arrays[1], period)
        if name in ("COVARIANCE", "COVIANCE", "COV"):
            period = _period(args[2])
            def cov(window):
                x, y = window
                return np.mean((x - x.mean(axis=0)) * (y - y.mean(axis=0)), axis=0)
            return _rolling_pair(arrays[0], arrays[1], period, cov)
        if name in ("STDDEV", "TS_STDDEV"):
            return _rolling(arrays[0], _period(args[1]), lambda window: window.std(axis=0, ddof=1))
        if name in ("STD", "STDEV"):
            return _rolling(arrays[0], _period(args[1]), lambda window: window.std(axis=0, ddof=0))
        if name in ("MA", "MEAN", "TS_MEAN"):
            return _rolling(arrays[0], _period(args[1]), lambda window: np.mean(window, axis=0))
        if name in ("SUM", "TS_SUM"):
            return _rolling(arrays[0], _period(args[1]), lambda window: np.sum(window, axis=0))
        if name in ("TS_MIN", "TSMIN"):
            return _rolling_extreme(arrays[0], _period(args[1]), maximum=False)
        if name in ("TS_MAX", "TSMAX"):
            return _rolling_extreme(arrays[0], _period(args[1]), maximum=True)
        if name in ("MAX", "MIN") and len(args) == 2:
            constant = _constant_period(args[1])
            if constant is not None:
                return _rolling_extreme(arrays[0], constant, maximum=name == "MAX")
            return np.fmax(arrays[0], arrays[1]) if name == "MAX" else np.fmin(arrays[0], arrays[1])
        if name in ("PRODUCT", "PROD", "TS_PRODUCT"):
            return _rolling(arrays[0], _period(args[1]), lambda window: np.prod(window, axis=0))
        if name == "COUNT":
            return _rolling(arrays[0], _period(args[1]), lambda window: np.count_nonzero(window > 0.0, axis=0).astype(np.float64))
        if name == "SUMIF":
            period = _period(args[1]); data, condition = arrays[0], arrays[2]
            selected = np.where(condition > 0.0, data, 0.0)
            return _rolling(selected, period, lambda window: np.sum(window, axis=0))
        if name == "FILTER":
            return np.where((arrays[1] != 0.0) & np.isfinite(arrays[1]), arrays[0], np.nan)
        if name == "SMA":
            return _sma(arrays[0], _period(args[1]), float(np.asarray(args[2]).flat[0]) if len(args) > 2 else 1.0)
        if name == "WMA":
            period = _period(args[1]); weights = np.arange(1.0, period + 1.0)
            return _rolling(arrays[0], period, lambda window: np.sum(window * weights[:, None], axis=0) / weights.sum())
        if name == "SEQUENCE":
            return variables["SEQUENCE"]
        if name == "GTJA_ALPHA143":
            close = arrays[0]; output = np.full(shape, np.nan)
            for col in range(shape[1]):
                alpha = 1.0
                for row in range(shape[0]):
                    if row and close[row, col] > close[row - 1, col] and close[row - 1, col] != 0.0:
                        alpha *= (close[row, col] - close[row - 1, col]) / close[row - 1, col]
                    output[row, col] = alpha
            return output
        if name == "REGBETA":
            return _regression(arrays[0], arrays[1:-1], _period(args[-1]), residual=False)
        if name == "REGRESI":
            return _regression(arrays[0], arrays[1:-1], _period(args[-1]), residual=True)
        raise ValueError(f"unsupported formula function: {name}")

    with np.errstate(all="ignore"):
        return np.asarray(visit(tree), dtype=np.float64)


def _constant_period(value):
    array = np.asarray(value)
    if array.ndim == 0:
        scalar = float(array)
    else:
        scalar = float(array.flat[0])
        if not np.isfinite(array).all() or not np.equal(array, scalar).all():
            return None
    if math.isfinite(scalar) and scalar >= 1 and scalar.is_integer():
        return int(scalar)
    return None


def _rolling_pair(left, right, period, reducer):
    rows, columns = left.shape
    output = np.full((rows, columns), np.nan)
    for end in range(period - 1, rows):
        x = left[end - period + 1 : end + 1]
        y = right[end - period + 1 : end + 1]
        valid = np.isfinite(x).all(axis=0) & np.isfinite(y).all(axis=0)
        if valid.any(): output[end, valid] = reducer((x[:, valid], y[:, valid]))
    return output


def _rolling_correlation(left, right, period):
    """Compute rolling Pearson correlation with the documented TA-style sums."""
    rows, columns = left.shape
    output = np.full((rows, columns), np.nan)
    epsilon = np.finfo(np.float64).eps
    for col in range(columns):
        x_values, y_values = left[:, col], right[:, col]
        if period == 2:
            for end in range(1, rows):
                x0, x1 = x_values[end - 1], x_values[end]
                y0, y1 = y_values[end - 1], y_values[end]
                if not (np.isfinite([x0, x1, y0, y1]).all()):
                    continue
                dx, dy = x1 - x0, y1 - y0
                if dx != 0.0 and dy != 0.0:
                    output[end, col] = 1.0 if np.signbit(dx) == np.signbit(dy) else -1.0
            continue
        if np.isfinite(x_values).all() and np.isfinite(y_values).all():
            x_change_prefix = np.concatenate(
                ([0], np.cumsum(x_values[1:] != x_values[:-1], dtype=np.int64))
            )
            y_change_prefix = np.concatenate(
                ([0], np.cumsum(y_values[1:] != y_values[:-1], dtype=np.int64))
            )
            shift_x, shift_y = float(x_values[0]), float(y_values[0])
            sx = sy = sxx = syy = sxy = 0.0
            for index in range(period - 1):
                x, y = float(x_values[index] - shift_x), float(y_values[index] - shift_y)
                sx += x; sxx += x * x; sxy += x * y
                sy += y; syy += y * y
            output_index = 0
            bars_since_reseed = 32 * period
            leaving_x = leaving_y = 0.0
            inv_period = 1.0 / period
            for today in range(period - 1, rows):
                x = float(x_values[today] - shift_x)
                y = float(y_values[today] - shift_y)
                sx += x; sxx += x * x; sxy += x * y
                sy += y; syy += y * y
                var_x = sxx - sx * sx * inv_period
                var_y = syy - sy * sy * inv_period
                cov = sxy - sx * sy * inv_period
                bars_since_reseed -= 1
                if (var_x < 1e-6 * sxx or var_y < 1e-6 * syy
                        or leaving_x > 1e6 * sxx or leaving_y > 1e6 * syy
                        or bars_since_reseed == 0):
                    bars_since_reseed = 32 * period
                    start = today + 1 - period
                    shift_x = sum(float(value) for value in x_values[start : today + 1]) * inv_period
                    shift_y = sum(float(value) for value in y_values[start : today + 1]) * inv_period
                    sx = sy = sxx = syy = sxy = 0.0
                    for index in range(start, today + 1):
                        x = float(x_values[index] - shift_x)
                        y = float(y_values[index] - shift_y)
                        sx += x; sxx += x * x; sxy += x * y
                        sy += y; syy += y * y
                    var_x = sxx - sx * sx * inv_period
                    var_y = syy - sy * sy * inv_period
                    cov = sxy - sx * sy * inv_period
                    if var_x < 0.0: var_x = 0.0
                    if var_y < 0.0: var_y = 0.0
                product = var_x * var_y
                floor_x = 64.0 * epsilon * abs(sxx + period * shift_x * shift_x)
                floor_y = 64.0 * epsilon * abs(syy + period * shift_y * shift_y)
                start = today + 1 - period
                constant_x = x_change_prefix[today] == x_change_prefix[start]
                constant_y = y_change_prefix[today] == y_change_prefix[start]
                if (not constant_x and not constant_y
                        and abs(var_x) > floor_x and abs(var_y) > floor_y and product > 0.0):
                    correlation = min(1.0, max(-1.0, cov / math.sqrt(product)))
                    output[today, col] = 0.0 if abs(correlation) <= 128.0 * epsilon else correlation
                trailing_x = float(x_values[output_index] - shift_x)
                trailing_y = float(y_values[output_index] - shift_y)
                output_index += 1
                leaving_x, leaving_y = trailing_x * trailing_x, trailing_y * trailing_y
                sx -= trailing_x; sxx -= leaving_x; sxy -= trailing_x * trailing_y
                sy -= trailing_y; syy -= leaving_y
        else:
            for end in range(period - 1, rows):
                x = x_values[end - period + 1 : end + 1]
                y = y_values[end - period + 1 : end + 1]
                if not (np.isfinite(x).all() and np.isfinite(y).all()):
                    continue
                if np.all(x == x[0]) or np.all(y == y[0]):
                    continue
                size = float(period)
                mean_x = sum(float(value) for value in x) / size
                mean_y = sum(float(value) for value in y) / size
                centered_x = [float(value) - mean_x for value in x]
                centered_y = [float(value) - mean_y for value in y]
                var_x = sum(value * value for value in centered_x)
                var_y = sum(value * value for value in centered_y)
                sum_x2 = sum(float(value * value) for value in x)
                sum_y2 = sum(float(value * value) for value in y)
                floor_x = 64.0 * size * epsilon * abs(sum_x2 / size)
                floor_y = 64.0 * size * epsilon * abs(sum_y2 / size)
                if abs(var_x) <= floor_x or abs(var_y) <= floor_y:
                    continue
                cov = sum(a * b for a, b in zip(centered_x, centered_y))
                correlation = cov / math.sqrt(var_x * var_y)
                output[end, col] = 0.0 if abs(correlation) <= 128.0 * epsilon else correlation
    return output


def _regression(response, predictors, period, residual):
    rows, columns = response.shape
    output = np.full((rows, columns), np.nan)
    for end in range(period - 1, rows):
        start = end + 1 - period
        for col in range(columns):
            y = response[start : end + 1, col]
            xs = [predictor[start : end + 1, col] for predictor in predictors]
            valid = np.isfinite(y)
            for x in xs: valid &= np.isfinite(x)
            if valid.sum() < len(xs) + 1:
                continue
            design = np.column_stack([np.ones(valid.sum()), *(x[valid] for x in xs)])
            coefficients, _, rank, _ = np.linalg.lstsq(design, y[valid], rcond=None)
            if rank != design.shape[1]:
                continue
            if residual:
                current = response[end, col]
                current_x = [x[end - start] for x in xs]
                if np.isfinite(current) and all(np.isfinite(x) for x in current_x):
                    output[end, col] = current - coefficients[0] - sum(c * x for c, x in zip(coefficients[1:], current_x))
            elif len(xs) == 1:
                output[end, col] = coefficients[1]
    return output


def evaluate_library(manifest_path: Path, fields):
    import json

    manifest = json.loads(Path(manifest_path).read_text(encoding="utf-8"))
    return {name: evaluate(expression, fields) for name, expression in manifest["formulas"].items()}


def sample_rows():
    return [0, 1, 4, 19, 20, 59, 99, 100, 151, 199, 250, 251, 300, 399, 519]
