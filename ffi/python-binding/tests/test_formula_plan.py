"""Regression tests for the reusable formula plan API."""

import numpy as np
import pytest

import finkit


def _ohlcv(size: int = 64):
    close = np.linspace(10.0, 20.0, size, dtype=np.float64)
    open_ = close - 0.25
    high = close + 0.5
    low = close - 0.5
    volume = np.full(size, 1000.0, dtype=np.float64)
    return open_, high, low, close, volume


def test_compiled_formula_reuses_plan_and_returns_numpy_arrays():
    open_, high, low, close, volume = _ohlcv()
    plan = finkit.CompiledFormula("MA(CLOSE, 3)")

    assert plan.source == "MA(CLOSE, 3)"
    first = plan.eval(open_, high, low, close, volume)
    second = plan.eval(open_, high, low, close + 1.0, volume)

    assert isinstance(first["__result__"], np.ndarray)
    assert first["__result__"].shape == close.shape
    assert first["__result__"].dtype == np.float64
    assert not np.array_equal(first["__result__"], second["__result__"])


def test_compiled_formula_kama_uses_canonical_numeric_kernel():
    open_, high, low, close, volume = _ohlcv(96)
    compiled = finkit.CompiledFormula("KAMA(CLOSE, 20)")

    result = compiled.eval_zero_copy(open_, high, low, close, volume)["__result__"]

    np.testing.assert_allclose(
        result,
        finkit.kama(close, timeperiod=20),
        equal_nan=True,
    )


@pytest.mark.parametrize(
    ("source", "reference"),
    [
        ("STD(CLOSE, 20)", lambda close: finkit.stddev(close, timeperiod=20, nbdev=1.0)),
        (
            "BOLL(CLOSE, 20, 2)",
            lambda close: finkit.bollinger_bands(
                close, timeperiod=20, nbdevup=2.0, nbdevdn=2.0, matype=0
            )[0],
        ),
    ],
)
def test_compiled_formula_rolling_projections_match_public_api(source, reference):
    open_, high, low, close, volume = _ohlcv(1_024)
    result = finkit.CompiledFormula(source).eval_zero_copy(
        open_, high, low, close, volume
    )["__result__"]
    np.testing.assert_allclose(result, reference(close), equal_nan=True, rtol=1e-12, atol=1e-12)


@pytest.mark.parametrize(
    ("source", "reference"),
    [
        ("MA(CLOSE, 5)", lambda close: finkit.sma(close, 5)),
        ("EMA(CLOSE, 5)", lambda close: finkit.ema(close, 5)),
        ("WMA(CLOSE, 5)", lambda close: finkit.wma(close, 5)),
        ("KAMA(CLOSE, 5)", lambda close: finkit.kama(close, 5)),
        ("RSI(CLOSE, 5)", lambda close: finkit.rsi(close, 5)),
        ("MOM(CLOSE, 5)", lambda close: finkit.mom(close, 5)),
        ("ROC(CLOSE, 5)", lambda close: finkit.roc(close, 5)),
    ],
)
def test_compiled_formula_common_unary_calls_match_canonical_api(source, reference):
    open_, high, low, close, volume = _ohlcv(96)
    result = finkit.CompiledFormula(source).eval_zero_copy(
        open_, high, low, close, volume
    )["__result__"]
    np.testing.assert_allclose(result, reference(close), equal_nan=True)


@pytest.mark.parametrize(
    ("source", "reference"),
    [
        ("MAX(CLOSE, 5)", lambda o, h, l, c, v: finkit.max(c, 5)),
        ("MIN(CLOSE, 5)", lambda o, h, l, c, v: finkit.min(c, 5)),
        ("SUM(CLOSE, 5)", lambda o, h, l, c, v: finkit.sum(c, 5)),
        ("ROCP(CLOSE, 5)", lambda o, h, l, c, v: finkit.rocp(c, 5)),
        ("ROCR(CLOSE, 5)", lambda o, h, l, c, v: finkit.rocr(c, 5)),
        ("ROCR100(CLOSE, 5)", lambda o, h, l, c, v: finkit.rocr100(c, 5)),
        ("NATR(HIGH, LOW, CLOSE, 5)", lambda o, h, l, c, v: finkit.natr(h, l, c, 5)),
        ("CCI(HIGH, LOW, CLOSE, 5)", lambda o, h, l, c, v: finkit.cci(h, l, c, 5)),
        (
            "MFI(HIGH, LOW, CLOSE, VOLUME, 5)",
            lambda o, h, l, c, v: finkit.mfi(h, l, c, v, 5),
        ),
        (
            "ADOSC(HIGH, LOW, CLOSE, VOLUME, 3, 10)",
            lambda o, h, l, c, v: finkit.adosc(h, l, c, v, 3, 10),
        ),
        ("OBV(CLOSE, VOLUME)", lambda o, h, l, c, v: finkit.obv(c, v)),
        ("AD(HIGH, LOW, CLOSE, VOLUME)", lambda o, h, l, c, v: finkit.ad(h, l, c, v)),
        ("TRIMA(CLOSE, 5)", lambda o, h, l, c, v: finkit.trima(c, 5)),
    ],
)
def test_compiled_formula_extended_canonical_kernels(source, reference):
    open_, high, low, close, volume = _ohlcv(96)
    result = finkit.CompiledFormula(source).eval_zero_copy(
        open_, high, low, close, volume
    )["__result__"]
    np.testing.assert_allclose(
        result,
        reference(open_, high, low, close, volume),
        equal_nan=True,
    )


def test_compiled_formula_rejects_mismatched_lengths():
    open_, high, low, close, volume = _ohlcv()

    with pytest.raises(ValueError, match=r"expected"):
        finkit.CompiledFormula("MA(CLOSE, 3)").eval(
            open_[:-1], high, low, close, volume
        )


def test_indicator_package_api_returns_numpy_array():
    _, _, _, close, _ = _ohlcv()

    result = finkit.sma(close, timeperiod=3)

    assert isinstance(result, np.ndarray)
    assert result.shape == close.shape

def test_legacy_formula_api_also_returns_numpy_arrays():
    open_, high, low, close, volume = _ohlcv()

    result = finkit.formula_eval(
        "MA(CLOSE, 3)", open_, high, low, close, volume
    )

    assert isinstance(result["__result__"], np.ndarray)
    assert result["__result__"].shape == close.shape


def test_formula_api_reports_and_selects_backend_without_changing_default():
    open_, high, low, close, volume = _ohlcv()
    assert finkit.formula_backend() == "tree"
    assert finkit.formula_backend("PLAN") == "plan"

    tree = finkit.formula_eval("MA(CLOSE, 5)", open_, high, low, close, volume)
    plan = finkit.formula_eval(
        "MA(CLOSE, 5)", open_, high, low, close, volume, backend="plan"
    )
    np.testing.assert_allclose(
        plan["__result__"], tree["__result__"], equal_nan=True
    )

    with pytest.raises(ValueError, match="tree.*plan"):
        finkit.formula_backend("jit")


def test_formula_dialect_api_accepts_explicit_backend():
    open_, high, low, close, volume = _ohlcv()
    result = finkit.formula_eval_dialect(
        "MA(CLOSE, 5)", open_, high, low, close, volume,
        dialect="alpha_ta", backend="plan"
    )
    np.testing.assert_allclose(
        result["__result__"], finkit.sma(close, 5), equal_nan=True
    )


def test_compiled_formula_zero_copy_rejects_non_contiguous_inputs():
    open_, high, low, close, volume = _ohlcv(32)
    plan = finkit.CompiledFormula("MA(CLOSE, 3)")
    with pytest.raises((TypeError, ValueError)):
        plan.eval_zero_copy(
            open_[::2], high[::2], low[::2], close[::2], volume[::2]
        )


def test_compiled_formula_eval_range_matches_full_result():
    open_, high, low, close, volume = _ohlcv(64)
    plan = finkit.CompiledFormula("MA(CLOSE, 5)")
    full = plan.eval(open_, high, low, close, volume)["__result__"]
    partial = plan.eval_range(open_, high, low, close, volume, 10, 32)["__result__"]
    np.testing.assert_allclose(partial, full[10:32], equal_nan=True)


def test_compiled_formula_append_bar_and_eval_last():
    open_, high, low, close, volume = _ohlcv(8)
    plan = finkit.CompiledFormula("MA(CLOSE, 3)")
    plan.eval(open_, high, low, close, volume)
    plan.reserve_bars(2)
    plan.append_bar(20.0, 21.0, 19.0, 21.0, 1200.0)
    plan.append_bar(21.0, 22.0, 20.0, 22.0, 1300.0)
    assert plan.eval_last() == pytest.approx(np.mean([close[-1], 21.0, 22.0]))


def test_legacy_zero_copy_api_uses_numpy_result_for_contiguous_arrays():
    open_, high, low, close, volume = _ohlcv(32)
    result = finkit.formula_eval_zero_copy(
        "MA(CLOSE, 3)", open_, high, low, close, volume
    )
    assert isinstance(result["__result__"], np.ndarray)
    np.testing.assert_allclose(
        result["__result__"], finkit.sma(close, timeperiod=3), equal_nan=True
    )


def test_compiled_formula_reset_discards_stream_context():
    open_, high, low, close, volume = _ohlcv(8)
    plan = finkit.CompiledFormula("MA(CLOSE, 3)")
    plan.eval(open_, high, low, close, volume)
    plan.append_bar(20.0, 21.0, 19.0, 21.0, 1200.0)
    plan.reset()
    with pytest.raises(ValueError, match=r"previous eval"):
        plan.eval_last()
