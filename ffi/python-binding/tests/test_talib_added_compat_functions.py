"""Differential contracts for the direct TA-Lib extension wrappers."""

import numpy as np
import pytest
import talib

import finkit


def _market_data(size: int, seed: int):
    rng = np.random.default_rng(seed)
    close = 100.0 + np.cumsum(rng.normal(0.0, 0.8, size))
    open_ = close + rng.normal(0.0, 0.25, size)
    high = np.maximum(open_, close) + rng.uniform(0.0, 0.5, size)
    low = np.minimum(open_, close) - rng.uniform(0.0, 0.5, size)
    volume = rng.uniform(1.0, 1_000_000.0, size)
    return open_, high, low, close, volume


def _talib_reference(name, *args, **kwargs):
    """Return None when the installed TA-Lib build has no such reference API."""
    function = getattr(talib, name, None)
    return None if function is None else function(*args, **kwargs)


def _assert_talib_equal(actual, expected):
    if isinstance(actual, tuple):
        assert isinstance(expected, tuple)
        assert len(actual) == len(expected)
        for actual_part, expected_part in zip(actual, expected):
            _assert_talib_equal(actual_part, expected_part)
        return
    np.testing.assert_array_equal(np.isnan(actual), np.isnan(expected))
    np.testing.assert_allclose(actual, expected, rtol=1e-8, atol=1e-8, equal_nan=True)


def test_numpy_direct_metadata_skips_redundant_package_conversion():
    for name in (
        "add",
        "div",
        "vortex",
        "zscore",
        "heikin_ashi",
        "ha",
        "mult",
        "qstick",
        "sub",
        "max",
        "min",
        "minmax",
        "nvi",
        "pvi",
        "pvt",
        "marketfi",
        "wad",
    ):
        assert name in finkit._native_numpy_direct
        if name in finkit._compat_numpy_direct:
            assert getattr(finkit, name) is getattr(finkit._native, name)
        else:
            assert getattr(finkit, name).__wrapped__ is getattr(finkit._native, name)

    open_, high, low, close, _ = _market_data(32, 17)
    outputs = (
        finkit.vortex(high, low, close),
        finkit.zscore(close),
        finkit.heikin_ashi(open_, high, low, close),
        finkit.min(close, timeperiod=10),
        finkit.max(close, timeperiod=10),
        finkit.minmax(close, timeperiod=10),
    )
    for output in outputs:
        parts = output if isinstance(output, tuple) else (output,)
        assert all(isinstance(part, np.ndarray) for part in parts)


def test_all_talib_candlestick_wrappers_are_numpy_direct():
    candlesticks = [name.lower() for name in talib.get_functions() if name.startswith("CDL")]
    assert candlesticks
    for name in candlesticks:
        assert name in finkit._native_numpy_direct
        assert getattr(finkit, name) is getattr(finkit._native, name)


def test_small_price_transforms_preserve_array_like_fallbacks():
    open_, high, low, close, _ = _market_data(128, 29)
    input_variants = (
        (open_, high, low, close),
        tuple(values.astype(np.float32) for values in (open_, high, low, close)),
        tuple(values[::-1] for values in (open_, high, low, close)),
        tuple(values.tolist() for values in (open_, high, low, close)),
    )
    for open_values, high_values, low_values, close_values in input_variants:
        normalized = [
            np.ascontiguousarray(values, dtype=np.float64)
            for values in (open_values, high_values, low_values, close_values)
        ]
        open_array, high_array, low_array, close_array = normalized
        np.testing.assert_allclose(
            finkit.avgprice(open_values, high_values, low_values, close_values),
            (open_array + high_array + low_array + close_array) / 4.0,
        )
        np.testing.assert_allclose(
            finkit.medprice(high_values, low_values),
            (high_array + low_array) / 2.0,
        )
        np.testing.assert_allclose(
            finkit.typprice(high_values, low_values, close_values),
            (high_array + low_array + close_array) / 3.0,
        )
        np.testing.assert_allclose(
            finkit.wclprice(high_values, low_values, close_values),
            (high_array + low_array + 2.0 * close_array) / 4.0,
        )


def test_added_unary_talib_compat_functions_match_reference():
    for size, seed in ((64, 1), (257, 2), (2048, 3)):
        open_, high, low, close, volume = _market_data(size, seed)
        cases = (
            (finkit.avgdev(close, timeperiod=14), _talib_reference("AVGDEV", close, timeperiod=14)),
            (finkit.dpo(close, timeperiod=20), _talib_reference("DPO", close, timeperiod=20)),
            (finkit.er(close, timeperiod=10), _talib_reference("ER", close, timeperiod=10)),
            (finkit.fosc(close, timeperiod=5), _talib_reference("FOSC", close, timeperiod=5)),
            (
                finkit.percentrank(close, timeperiod=30),
                _talib_reference("PERCENTRANK", close, timeperiod=30),
            ),
            (finkit.rma(close, timeperiod=30), _talib_reference("RMA", close, timeperiod=30)),
            (finkit.vhf(close, timeperiod=28), _talib_reference("VHF", close, timeperiod=28)),
            (finkit.hma(close, timeperiod=20), _talib_reference("HMA", close, timeperiod=20)),
            (finkit.zlema(close, timeperiod=30), _talib_reference("ZLEMA", close, timeperiod=30)),
            (
                finkit.rvi(close, timeperiod=14, stddevperiod=10),
                _talib_reference("RVI", close, timeperiod=14, stddevperiod=10),
            ),
            (finkit.adr(high, low, timeperiod=14), _talib_reference("ADR", high, low, timeperiod=14)),
            (
                finkit.ao(high, low, fastperiod=5, slowperiod=34),
                _talib_reference("AO", high, low, fastperiod=5, slowperiod=34),
            ),
            (finkit.cmou(close, timeperiod=14), _talib_reference("CMOU", close, timeperiod=14)),
            (
                finkit.cvi(high, low, timeperiod=10, rocperiod=10),
                _talib_reference("CVI", high, low, timeperiod=10, rocperiod=10),
            ),
            (
                finkit.efi(close, volume, timeperiod=13),
                _talib_reference("EFI", close, volume, timeperiod=13),
            ),
            (finkit.marketfi(high, low, volume), _talib_reference("MARKETFI", high, low, volume)),
            (
                finkit.massi(high, low, fastperiod=9, slowperiod=25),
                _talib_reference("MASSI", high, low, fastperiod=9, slowperiod=25),
            ),
            (
                finkit.minus_dm(high, low, timeperiod=14),
                _talib_reference("MINUS_DM", high, low, timeperiod=14),
            ),
            (finkit.nvi(close, volume), _talib_reference("NVI", close, volume)),
            (
                finkit.plus_dm(high, low, timeperiod=14),
                _talib_reference("PLUS_DM", high, low, timeperiod=14),
            ),
            (finkit.pvi(close, volume), _talib_reference("PVI", close, volume)),
            (finkit.pvt(close, volume), _talib_reference("PVT", close, volume)),
            (
                finkit.qstick(open_, close, timeperiod=10),
                _talib_reference("QSTICK", open_, close, timeperiod=10),
            ),
            (finkit.rvol(volume, timeperiod=20), _talib_reference("RVOL", volume, timeperiod=20)),
            (
                finkit.tsi(close, firstperiod=25, secondperiod=13),
                _talib_reference("TSI", close, firstperiod=25, secondperiod=13),
            ),
            (finkit.vwma(close, volume, timeperiod=30), _talib_reference("VWMA", close, volume, timeperiod=30)),
            (finkit.wad(high, low, close), _talib_reference("WAD", high, low, close)),
            (
                finkit.ac(high, low, fastperiod=5, slowperiod=34, signalperiod=5),
                _talib_reference("AC", high, low, fastperiod=5, slowperiod=34, signalperiod=5),
            ),
            (
                finkit.accbands(high, low, close, timeperiod=20),
                _talib_reference("ACCBANDS", high, low, close, timeperiod=20),
            ),
            (
                finkit.cmf(high, low, close, volume, timeperiod=20),
                _talib_reference("CMF", high, low, close, volume, timeperiod=20),
            ),
            (
                finkit.coppock(close, wmaperiod=10, roc1period=11, roc2period=14),
                _talib_reference("COPPOCK", close, wmaperiod=10, roc1period=11, roc2period=14),
            ),
            (finkit.cumsum(close), _talib_reference("CUMSUM", close)),
            (
                finkit.eri(high, low, close, timeperiod=13),
                _talib_reference("ERI", high, low, close, timeperiod=13),
            ),
            (
                finkit.fractal(high, low, leftbars=2, rightbars=2),
                _talib_reference("FRACTAL", high, low, leftbars=2, rightbars=2),
            ),
            (finkit.ha(open_, high, low, close), _talib_reference("HA", open_, high, low, close)),
            (finkit.imi(open_, close, timeperiod=14), _talib_reference("IMI", open_, close, timeperiod=14)),
            (
                finkit.kc(high, low, close, timeperiod=20, atrperiod=10, nbdev=2.0),
                _talib_reference("KC", high, low, close, timeperiod=20, atrperiod=10, nbdev=2.0),
            ),
            (
                finkit.kdj(
                    high,
                    low,
                    close,
                    fastk_period=9,
                    slowk_period=3,
                    slowk_matype=13,
                    slowd_period=3,
                    slowd_matype=13,
                ),
                _talib_reference(
                    "KDJ",
                    high,
                    low,
                    close,
                    fastk_period=9,
                    slowk_period=3,
                    slowk_matype=13,
                    slowd_period=3,
                    slowd_matype=13,
                ),
            ),
            (
                finkit.percentile(close, timeperiod=30, percentile=50.0),
                _talib_reference("PERCENTILE", close, timeperiod=30, percentile=50.0),
            ),
            (
                finkit.pvo(volume, fastperiod=12, slowperiod=26, matype=1),
                _talib_reference("PVO", volume, fastperiod=12, slowperiod=26, matype=1),
            ),
            (
                finkit.smi(
                    high,
                    low,
                    close,
                    timeperiod=13,
                    fastperiod=2,
                    slowperiod=25,
                    signalperiod=9,
                ),
                _talib_reference(
                    "SMI",
                    high,
                    low,
                    close,
                    timeperiod=13,
                    fastperiod=2,
                    slowperiod=25,
                    signalperiod=9,
                ),
            ),
        )
        for actual, expected in cases:
            if expected is not None:
                _assert_talib_equal(actual, expected)


def test_hma_period_rounding_and_identity_match_talib():
    if not hasattr(talib, "HMA"):
        pytest.skip("installed TA-Lib build does not provide HMA")
    close = _market_data(512, 91)[3]
    for period in (1, 2, 3, 4, 5, 8, 14, 20, 30, 31, 100):
        _assert_talib_equal(
            finkit.hma(close, timeperiod=period),
            talib.HMA(close, timeperiod=period),
        )


def test_cmf_edge_windows_match_talib_contract():
    if not hasattr(talib, "CMF"):
        pytest.skip("installed TA-Lib build does not provide CMF")
    high = np.array([12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0] * 8)
    low = high - 2.0
    close = (high + low) / 2.0
    positive_volume = np.full_like(high, 100.0)

    cases = []
    flat_high = np.full_like(high, 10.0)
    cases.append((flat_high, flat_high, flat_high, positive_volume))
    cases.append((high, low, close, np.zeros_like(high)))

    missing_high = high.copy()
    missing_high[13] = np.nan
    cases.append((missing_high, low, close, positive_volume))

    negative_volume = -positive_volume
    cases.append((high, low, close, negative_volume))

    for high_case, low_case, close_case, volume_case in cases:
        _assert_talib_equal(
            finkit.cmf(high_case, low_case, close_case, volume_case, timeperiod=3),
            talib.CMF(high_case, low_case, close_case, volume_case, timeperiod=3),
        )


def test_percentile_rejects_period_below_talib_minimum():
    values = np.arange(8, dtype=np.float64)
    with pytest.raises(Exception):
        talib.PERCENTILE(values, timeperiod=1)
    with pytest.raises(Exception):
        finkit.percentile(values, timeperiod=1)


def test_cmou_rejects_period_below_talib_minimum():
    values = np.arange(8, dtype=np.float64)
    with pytest.raises(Exception):
        talib.CMOU(values, timeperiod=1)
    with pytest.raises(Exception):
        finkit.cmou(values, timeperiod=1)


def test_ac_fused_kernel_matches_talib_across_period_orderings():
    if not hasattr(talib, "AC"):
        pytest.skip("installed TA-Lib build does not provide AC")
    for size, seed in ((64, 11), (257, 12), (2048, 13)):
        _, high, low, _, _ = _market_data(size, seed)
        for fast, slow, signal in ((2, 5, 2), (5, 34, 5), (40, 10, 7)):
            actual = finkit.ac(
                high,
                low,
                fastperiod=fast,
                slowperiod=slow,
                signalperiod=signal,
            )
            expected = talib.AC(
                high,
                low,
                fastperiod=fast,
                slowperiod=slow,
                signalperiod=signal,
            )
            _assert_talib_equal(actual, expected)


def test_rvol_rolling_kernel_matches_talib_across_periods():
    if not hasattr(talib, "RVOL"):
        pytest.skip("installed TA-Lib build does not provide RVOL")
    for size, seed in ((128, 21), (257, 22), (2048, 23)):
        volume = _market_data(size, seed)[4]
        for period in (1, 2, 20, 127):
            actual = finkit.rvol(volume, timeperiod=period)
            expected = talib.RVOL(volume, timeperiod=period)
            _assert_talib_equal(actual, expected)
