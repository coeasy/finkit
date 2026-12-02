"""The one-line factor-library entry point, and the contract it must keep.

The M0-3 acceptance criterion is that a trial user can call
``finkit.factor_library("alpha158")`` and get the library. These tests hold the
Python surface to the same numbers the Rust side asserts, because a binding that
silently returned a different library size would look perfectly healthy from
Python while the two surfaces diverged.

Run with::

    python -m pytest ffi/python-binding/tests/test_factor_library.py
"""

import numpy as np
import pytest
from pathlib import Path

import finkit
from factor_reference import _panel_market, evaluate_library

#: The shipped totals. Pinned in `core/src/factors.rs` too; if the two disagree
#: the binding is not exposing the same libraries the crate builds.
ALPHA158_FACTORS = 158
SHIPPED_REGISTRY_FACTORS = 167


def _market(size: int = 128):
    """A synthetic market with *varying* volume.

    Volume has to move so price-volume factors do not collapse to an all-NaN
    result on a zero-variance fixture.
    """
    index = np.arange(size, dtype=np.float64)
    close = 100.0 + np.sin(index * 0.11) * 4.0 + index * 0.02
    return {
        "open": close - 0.5,
        "high": close + 1.0,
        "low": close - 1.0,
        "close": close,
        "volume": 10_000.0 + np.cos(index * 0.31) * 800.0,
        "vwap": (close + 1.0 + close - 1.0 + close) / 3.0,
    }


def _factor_panel_market(rows: int = 520, columns: int = 8):
    """Build a moving multi-asset fixture for complete formula-library sweeps."""
    time = np.arange(rows, dtype=np.float64)[:, None]
    symbol = np.arange(columns, dtype=np.float64)[None, :]
    phase = time * 0.073 + symbol * 1.17
    noise = np.mod(
        np.sin(
            (time + 1.0) * (symbol + 3.0) * 12.9898
            + np.sin(time * 78.233 + symbol * 3.0 * 4.17) * 37.719
        )
        * 43_758.5453,
        1.0,
    )
    volume_noise = np.mod(
        np.sin(
            (time + 1.0) * (symbol + 7.0) * 12.9898
            + np.sin(time * 78.233 + symbol * 7.0 * 4.17) * 37.719
        )
        * 43_758.5453,
        1.0,
    )
    close = 100.0 + time * 0.01 + np.sin(phase) * 2.0 + noise * 10.0
    open_ = close * (1.0 + 0.007 * np.cos(time * 0.097 + symbol * 2.3))
    high = np.maximum(open_, close) * 1.012
    low = np.minimum(open_, close) * 0.988
    volume = 5_000.0 + volume_noise * 30_000.0
    vwap = (open_ + high + low + close) * 0.25 + np.sin(phase * 0.31) * 0.02
    index_close = np.broadcast_to(
        2_500.0 + time * 0.1 + np.sin(time * 0.04) * 10.0, (rows, columns)
    ).copy()
    index_open = index_close * (1.0 + 0.002 * np.cos(time * 0.1))
    fields = {
        "open": np.ascontiguousarray(open_),
        "high": np.ascontiguousarray(high),
        "low": np.ascontiguousarray(low),
        "close": np.ascontiguousarray(close),
        "volume": np.ascontiguousarray(volume),
        "vwap": np.ascontiguousarray(vwap),
        "cap": np.ascontiguousarray(
            close * (1_000_000.0 + symbol * 175_000.0 + time * 31.0)
        ),
        "sector": np.ascontiguousarray(
            np.broadcast_to(symbol % 2, (rows, columns)).copy()
        ),
        "industry": np.ascontiguousarray(
            np.broadcast_to(symbol % 4, (rows, columns)).copy()
        ),
        "subindustry": np.ascontiguousarray(np.broadcast_to(symbol, (rows, columns))),
        "index_open": np.ascontiguousarray(index_open),
        "index_close": np.ascontiguousarray(index_close),
        "mkt": np.ascontiguousarray(0.001 * np.sin(phase * 0.7)),
        "smb": np.ascontiguousarray(0.002 * np.cos(phase * 1.1)),
        "hml": np.ascontiguousarray(0.0015 * np.sin(phase * 0.9)),
    }
    timestamps = np.arange(rows, dtype=np.int64)
    symbols = [f"S{index:02}" for index in range(columns)]
    return timestamps, symbols, fields


def test_available_libraries_are_advertised():
    assert finkit.available_factor_libraries() == [
        "alpha158",
        "amihud",
        "classic_fundamental",
        "classic_liquidity",
        "classic_momentum",
        "classic_risk",
        "classic_value",
        "gtja_alpha191",
    ]


def test_classic_fundamental_catalog_uses_point_in_time_panel_fields():
    library = finkit.factor_library("classic_fundamental")
    assert library.names() == [
        "ACCRUALS_ROA",
        "ASSET_GROWTH",
        "F_SCORE",
        "GROSS_PROFITABILITY",
        "SHARE_ISSUANCE_1Y",
    ]
    assert library.dependencies("ACCRUALS_ROA") == [
        "average_total_assets",
        "cash_flow_operations",
        "net_income",
    ]

    values = library.evaluate_panel_all(
        np.array([20260101, 20260102, 20260103, 20260104], dtype=np.int64),
        ["AAA"],
        {
            "net_income": np.array([[100.0], [120.0], [130.0], [140.0]]),
            "cash_flow_operations": np.array([[80.0], [100.0], [100.0], [110.0]]),
            "average_total_assets": np.array([[200.0], [220.0], [230.0], [240.0]]),
            "gross_profit": np.array([[60.0], [80.0], [90.0], [100.0]]),
            "total_assets": np.array([[300.0], [330.0], [350.0], [370.0]]),
            "prior_total_assets": np.array([[250.0], [300.0], [320.0], [340.0]]),
            "shares_outstanding": np.array([[110.0], [115.0], [120.0], [125.0]]),
            "prior_shares_outstanding": np.array([[100.0], [110.0], [115.0], [120.0]]),
            "roa": np.array([[0.1], [-0.1], [0.03], [0.04]]),
            "prior_roa": np.array([[0.08], [0.02], [0.01], [0.02]]),
            "cfo_to_assets": np.array([[0.12], [0.05], [0.02], [0.03]]),
            "leverage": np.array([[0.3], [0.5], [0.2], [0.2]]),
            "prior_leverage": np.array([[0.4], [0.4], [0.25], [0.3]]),
            "current_ratio": np.array([[1.5], [1.0], [1.1], [np.inf]]),
            "prior_current_ratio": np.array([[1.2], [1.2], [1.0], [0.9]]),
            "gross_margin": np.array([[0.4], [0.3], [0.5], [0.5]]),
            "prior_gross_margin": np.array([[0.35], [0.35], [0.45], [0.4]]),
            "asset_turnover": np.array([[0.8], [0.9], [np.nan], [0.6]]),
            "prior_asset_turnover": np.array([[0.7], [0.8], [0.4], [0.5]]),
        },
    )

    assert values["ACCRUALS_ROA"][:2, 0] == pytest.approx([0.1, 20.0 / 220.0])
    assert values["GROSS_PROFITABILITY"][:2, 0] == pytest.approx([0.2, 80.0 / 330.0])
    assert values["ASSET_GROWTH"][:2, 0] == pytest.approx([0.2, 0.1])
    assert values["SHARE_ISSUANCE_1Y"][:2, 0] == pytest.approx([0.1, 115.0 / 110.0 - 1.0])
    assert values["F_SCORE"][:2, 0] == pytest.approx([8.0, 3.0])
    assert np.isnan(values["F_SCORE"][2:, 0]).all(), "non-finite inputs must not score as zero"


def test_factor_catalog_reflects_installed_runtime_and_separates_data_sources():
    catalog = finkit.factor_catalog()
    assert catalog["schema_version"] == 1
    entries = catalog["entries"]
    assert len({entry["id"] for entry in entries}) == len(entries)
    by_id = {entry["id"]: entry for entry in entries}

    assert by_id["feature_set/alpha360"]["feature_count"] == 360
    assert by_id["feature_set/alpha158"]["feature_count"] == 158
    assert by_id["factor_library/gtja_alpha191"]["factor_count"] == 191
    assert "rights have not been confirmed" in by_id[
        "factor_library/gtja_alpha191"
    ]["rights_status"]
    assert by_id["factor_library/classic_fundamental"]["factor_count"] == 5
    assert by_id["factor_library/classic_liquidity"]["panel_only_count"] == 6
    assert by_id["factor_library/classic_risk"]["factor_count"] == 5
    assert by_id["factor_library/classic_value"]["factor_count"] == 5
    assert by_id["factor_model/fama_french_3"]["factor_columns"] == [
        "mkt_rf",
        "smb",
        "hml",
    ]
    assert by_id["dataset/openap"]["availability"] == "optional_dependency"
    assert by_id["dataset/jensen_kelly_pedersen"]["availability"] == "local_file"
    assert by_id["dataset/welch_goyal"]["api"] == "load_goyal_welch_predictors"
    assert by_id["dataset/dgtw"]["api"] == "load_dgtw_dataset"
    assert by_id["dataset/hxz_global_q"]["api"] == "load_hxz_factor_data"
    assert by_id["dataset/china_global_q"]["api"] == "load_china_global_q_dataset"
    assert all("expression" not in entry for entry in entries)

    # Callers can annotate their copy without changing later catalog results.
    entries.clear()
    assert finkit.factor_catalog()["entries"]


def test_classic_value_catalog_uses_point_in_time_market_fields():
    library = finkit.factor_library("classic_value")
    assert library.names() == [
        "BOOK_TO_MARKET",
        "CASH_FLOW_TO_PRICE",
        "DIVIDEND_YIELD",
        "EARNINGS_TO_PRICE",
        "SALES_TO_PRICE",
    ]
    assert library.dependencies("BOOK_TO_MARKET") == ["book_equity", "market_cap"]

    values = library.evaluate_panel_all(
        np.array([20260101, 20260102], dtype=np.int64),
        ["AAA"],
        {
            "book_equity": np.array([[50.0], [60.0]]),
            "market_cap": np.array([[100.0], [120.0]]),
            "trailing_earnings": np.array([[10.0], [12.0]]),
            "cash_flow_operations": np.array([[8.0], [14.0]]),
            "trailing_revenue": np.array([[80.0], [96.0]]),
            "trailing_dividends": np.array([[2.0], [3.0]]),
        },
    )

    assert values["BOOK_TO_MARKET"][:, 0] == pytest.approx([0.5, 0.5])
    assert values["EARNINGS_TO_PRICE"][:, 0] == pytest.approx([0.1, 0.1])
    assert values["CASH_FLOW_TO_PRICE"][:, 0] == pytest.approx([0.08, 14.0 / 120.0])
    assert values["SALES_TO_PRICE"][:, 0] == pytest.approx([0.8, 0.8])
    assert values["DIVIDEND_YIELD"][:, 0] == pytest.approx([0.02, 0.025])


def test_classic_momentum_catalog_matches_daily_proxy_equations_and_warmup():
    library = finkit.factor_library("classic_momentum")
    assert library.names() == [
        "HIGH_52W",
        "MOM_12_1",
        "MOM_3_1",
        "MOM_6_1",
        "MOM_9_1",
        "REVERSAL_1M",
    ]
    assert library.expression("MOM_12_1") == "REF(CLOSE, 21)/REF(CLOSE, 252)-1"
    assert library.expression("REVERSAL_1M") == "REF(CLOSE, 1)/REF(CLOSE, 22)-1"

    close = np.exp(np.arange(300, dtype=np.float64) * 0.001)
    high = close * 1.02
    values = library.evaluate_panel_all(
        np.arange(close.size, dtype=np.int64),
        ["AAA"],
        {"close": close.reshape(-1, 1), "high": high.reshape(-1, 1)},
    )

    assert set(values) == set(library.names())
    assert all(result.shape == (300, 1) for result in values.values())
    assert np.isnan(values["MOM_12_1"][:252, 0]).all()
    assert values["MOM_12_1"][252, 0] == pytest.approx(
        close[231] / close[0] - 1.0
    )
    assert values["REVERSAL_1M"][22, 0] == pytest.approx(
        close[21] / close[0] - 1.0
    )
    assert np.isnan(values["HIGH_52W"][:251, 0]).all()
    np.testing.assert_allclose(
        values["HIGH_52W"][251:, 0], close[251:] / high[251:]
    )


def test_classic_risk_catalog_matches_daily_return_risk_definitions():
    library = finkit.factor_library("classic_risk")
    assert library.names() == [
        "MARKET_BETA_252D",
        "MAX_DAILY_RETURN_21D",
        "REALIZED_VOL_21D",
        "REALIZED_VOL_252D",
        "REALIZED_VOL_63D",
    ]
    assert library.expression("MAX_DAILY_RETURN_21D") == "MAX(RETURNS, 21)"

    index = np.arange(260, dtype=np.float64)
    market_returns = 0.01 * np.sin(index * 0.13) + 0.003 * np.cos(index * 0.047)
    returns = 0.001 + 1.7 * market_returns
    values = library.evaluate_panel_all(
        index.astype(np.int64),
        ["AAA"],
        {
            "returns": np.ascontiguousarray(returns.reshape(-1, 1)),
            "market_returns": np.ascontiguousarray(market_returns.reshape(-1, 1)),
        },
    )

    assert np.isnan(values["REALIZED_VOL_21D"][:20, 0]).all()
    assert np.isnan(values["REALIZED_VOL_63D"][:62, 0]).all()
    assert np.isnan(values["REALIZED_VOL_252D"][:251, 0]).all()
    assert values["MARKET_BETA_252D"][251, 0] == pytest.approx(1.7)
    assert values["MAX_DAILY_RETURN_21D"][20, 0] == pytest.approx(
        np.max(returns[:21])
    )
    assert values["REALIZED_VOL_21D"][20, 0] == pytest.approx(
        np.std(returns[:21], ddof=1)
    )


def test_amihud_catalog_calculates_rolling_illiquidity_from_dollar_volume():
    library = finkit.factor_library("amihud")
    assert library.names() == ["ILLIQ_21D", "ILLIQ_252D"]
    assert library.expression("ILLIQ_21D") == "AMIHUD(RETURNS, DOLLAR_VOLUME, 21)"

    close = np.array([100.0, 110.0, 99.0, 118.8], dtype=np.float64)
    dollar_volume = np.array([100.0, 100.0, 0.0, 200.0], dtype=np.float64)
    values = finkit.evaluate_panel_formula(
        "AMIHUD(RETURNS, DOLLAR_VOLUME, 2)",
        np.arange(close.size, dtype=np.int64),
        ["AAA"],
        {
            "close": np.ascontiguousarray(close.reshape(-1, 1)),
            "dollar_volume": np.ascontiguousarray(dollar_volume.reshape(-1, 1)),
        },
    )

    assert values.shape == (4, 1)
    assert np.isnan(values[0, 0])
    np.testing.assert_allclose(values[1:, 0], [0.001, 0.001, 0.001])


def test_amihud_named_21_day_factor_uses_panel_close_and_dollar_volume():
    library = finkit.factor_library("amihud")
    close = np.array([100.0] + [101.0] * 21, dtype=np.float64).reshape(-1, 1)
    dollar_volume = np.full_like(close, 100.0)

    values = library.evaluate_panel(
        "ILLIQ_21D",
        np.arange(close.shape[0], dtype=np.int64),
        ["AAA"],
        {
            "close": np.ascontiguousarray(close),
            "dollar_volume": np.ascontiguousarray(dollar_volume),
        },
    )

    assert values.shape == (22, 1)
    assert np.isnan(values[:20]).all()
    assert values[20, 0] == pytest.approx(0.000005)


def test_classic_liquidity_catalog_exposes_roll_and_corwin_schultz_daily_proxies():
    library = finkit.factor_library("classic_liquidity")
    assert library.names() == [
        "CS_SPREAD_21D",
        "CS_SPREAD_252D",
        "ILLIQ_21D",
        "ILLIQ_252D",
        "ROLL_SPREAD_21D",
        "ROLL_SPREAD_252D",
    ]
    assert library.expression("ROLL_SPREAD_21D") == "ROLL_SPREAD(CLOSE, 21)"
    assert library.expression("CS_SPREAD_21D") == "CORWIN_SCHULTZ(HIGH, LOW, 21)"

    index = np.arange(300)
    close = 100.0 + np.where(index % 2 == 0, 1.0, -1.0)
    high = close + 0.5
    low = close - 0.5
    volume = np.full(300, 1_000.0)
    result = library.evaluate_panel_all(
        index.astype(np.int64),
        ["AAA"],
        {
            "close": np.ascontiguousarray(close.reshape(-1, 1)),
            "high": np.ascontiguousarray(high.reshape(-1, 1)),
            "low": np.ascontiguousarray(low.reshape(-1, 1)),
            "volume": np.ascontiguousarray(volume.reshape(-1, 1)),
        },
    )

    assert np.isnan(result["ROLL_SPREAD_21D"][:21, 0]).all()
    assert result["ROLL_SPREAD_21D"][21, 0] > 0.0
    assert np.isnan(result["CS_SPREAD_21D"][:21, 0]).all()
    assert np.isfinite(result["CS_SPREAD_21D"][21:, 0]).all()
    assert np.all(result["CS_SPREAD_21D"][21:, 0] >= 0.0)


def test_alpha360_feature_set_has_stable_qlib_shape_and_column_order():
    feature_set = finkit.feature_set("alpha360")
    close = np.arange(1.0, 63.0) * 10.0
    market = {
        "open": close + 1.0,
        "high": close + 2.0,
        "low": close - 2.0,
        "close": close,
        "vwap": close + 0.5,
        "volume": np.arange(1.0, 63.0) * 100.0,
    }

    values = feature_set.evaluate(**market)

    assert finkit.available_feature_sets() == ["alpha158", "alpha360"]
    assert feature_set.name == "alpha360"
    assert len(feature_set) == 360
    assert len(feature_set.names()) == 360
    assert feature_set.names()[:3] == ["CLOSE59", "CLOSE58", "CLOSE57"]
    assert feature_set.names()[59:62] == ["CLOSE0", "OPEN59", "OPEN58"]
    assert feature_set.names()[-1] == "VOLUME0"
    assert values.shape == (len(close), 360)
    assert np.isnan(values[:59, 0]).all()
    assert values[59, 0] == pytest.approx(close[0] / close[59])
    assert values[61, 59] == 1.0
    assert values[61, 60] == pytest.approx(market["open"][2] / close[61])
    assert values[61, -1] == pytest.approx(1.0)


def test_alpha360_all_cells_match_the_qlib_reference_equations():
    feature_set = finkit.feature_set("alpha360")
    index = np.arange(73, dtype=np.float64)
    close = 100.0 + np.sin(index * 0.071) * 7.0 + index * 0.03
    market = {
        "open": close * (1.0 + np.cos(index * 0.13) * 0.004),
        "high": close * 1.012,
        "low": close * 0.988,
        "close": close,
        "vwap": close * (1.0 + np.sin(index * 0.19) * 0.002),
        "volume": 1_000.0 + index * 17.0 + np.cos(index * 0.11) * 23.0,
    }

    actual = feature_set.evaluate(**market)
    expected = np.full((len(index), 360), np.nan, dtype=np.float64)
    column = 0
    # Qlib's Alpha360 contract is Ref(field, lag) / current base field.
    # Construct every shifted reference in NumPy independently of the Rust
    # row-major matrix writer, including all 60 lags for every group.
    for group in ("close", "open", "high", "low", "vwap", "volume"):
        denominator = market["volume"] if group == "volume" else market["close"]
        values = market[group]
        for lag in range(59, -1, -1):
            shifted = np.full(len(index), np.nan, dtype=np.float64)
            if lag == 0:
                shifted[:] = values
            else:
                shifted[lag:] = values[:-lag]
            expected[:, column] = shifted / (
                denominator + 1e-12 if group == "volume" else denominator
            )
            column += 1

    np.testing.assert_array_equal(actual, expected)


def test_alpha158_feature_set_returns_q_lib_ordered_matrix():
    feature_set = finkit.feature_set("alpha158")
    close = np.arange(1.0, 129.0)
    market = {
        "open": close - 0.5,
        "high": close + 1.0,
        "low": close - 1.0,
        "close": close,
        "vwap": close,
        "volume": close * 100.0,
    }

    values = feature_set.evaluate(**market)

    assert len(feature_set) == 158
    assert len(feature_set.names()) == 158
    assert feature_set.names()[:4] == ["KMID", "KLEN", "KMID2", "KUP"]
    assert values.shape == (len(close), 158)
    assert values[100, feature_set.names().index("OPEN0")] == pytest.approx(
        market["open"][100] / close[100]
    )


def test_alpha360_rejects_unknown_sets_and_misaligned_inputs():
    with pytest.raises(ValueError, match="alpha360"):
        finkit.feature_set("not-a-feature-set")

    features = finkit.feature_set("alpha360")
    aligned = np.arange(3.0)
    with pytest.raises(ValueError, match="open"):
        features.evaluate(
            open=aligned[:2],
            high=aligned,
            low=aligned,
            close=aligned,
            vwap=aligned,
            volume=aligned,
        )


def test_alpha360_empty_input_preserves_matrix_width():
    empty = np.array([], dtype=np.float64)
    matrix = finkit.feature_set("alpha360").evaluate(
        open=empty,
        high=empty,
        low=empty,
        close=empty,
        vwap=empty,
        volume=empty,
    )
    assert matrix.shape == (0, 360)


def test_one_line_lookup_returns_the_library():
    library = finkit.factor_library("alpha158")

    assert library.name == "alpha158"
    assert len(library) == ALPHA158_FACTORS
    assert "MA20" in library
    assert "not-a-factor" not in library
    assert len(library.names()) == ALPHA158_FACTORS
    # Sorted and unique, so `names()` can be zipped against a reference table.
    assert library.names() == sorted(set(library.names()))


def test_gtja_alpha191_is_exposed_as_a_panel_only_catalog():
    library = finkit.factor_library("gtja_alpha191")

    assert library.name == "gtja_alpha191"
    assert len(library) == 191
    assert set(library.names()) == {f"Alpha{number}" for number in range(1, 192)}
    assert library.panel_only_names() == library.names()

    time = np.arange(48, dtype=np.float64)
    close = np.column_stack(
        [80.0 + time + np.sin(time / 2), 100.0 + time * 0.6 + np.cos(time / 3)]
    )
    values = library.evaluate_panel(
        "Alpha1",
        np.arange(time.size, dtype=np.int64),
        ["AAA", "BBB"],
        {
            "open": np.ascontiguousarray(close * 0.998),
            "close": np.ascontiguousarray(close),
            "volume": np.ascontiguousarray(close * 100.0 + 1000.0),
        },
    )
    assert values.shape == close.shape
    assert values.dtype == np.float64


def test_gtja_alpha191_full_catalog_executes_in_python():
    library = finkit.factor_library("gtja_alpha191")
    timestamps, symbols, fields = _factor_panel_market()

    values = library.evaluate_panel_all(timestamps, symbols, fields)

    assert set(values) == set(library.names())
    assert len(values) == 191
    for name, matrix in values.items():
        assert matrix.shape == (timestamps.size, len(symbols)), name
        assert np.isfinite(matrix).any(), name


@pytest.mark.parametrize(
    ("library_name", "manifest"),
    [
        ("gtja_alpha191", "gtja_alpha191/formulas_v1.json"),
    ],
)
def test_every_formula_matches_the_independent_numpy_reference(library_name, manifest):
    timestamps, symbols, fields = _panel_market()
    reference = evaluate_library(
        Path(__file__).parents[3] / "tests" / "golden" / Path(manifest), fields
    )
    actual = finkit.factor_library(library_name).evaluate_panel_all(
        timestamps, symbols, fields
    )

    assert set(actual) == set(reference)
    for name, expected in reference.items():
        nan_mismatch = np.argwhere(np.isnan(actual[name]) != np.isnan(expected))
        if nan_mismatch.size:
            row, column = nan_mismatch[0]
            raise AssertionError(
                f"{library_name}/{name} NaN mask differs at ({row}, {column}): "
                f"actual={actual[name][row, column]!r}, "
                f"reference={expected[row, column]!r}"
            )
        np.testing.assert_allclose(
            actual[name], expected, rtol=1e-8, atol=1e-8, equal_nan=True,
            err_msg=f"{library_name}/{name} differs from the independent reference",
        )


def test_panel_evaluation_rejects_mismatched_axis_shape():
    library = finkit.factor_library("gtja_alpha191")
    with pytest.raises(ValueError, match="shape"):
        library.evaluate_panel(
            "Alpha1",
            np.array([1, 2], dtype=np.int64),
            ["AAA", "BBB"],
            {"close": np.ones((2, 1), dtype=np.float64)},
        )


def test_panel_formula_composes_cross_section_and_rolling_operations():
    close = np.array(
        [[1.0, 10.0, 100.0], [2.0, 20.0, 200.0], [3.0, 30.0, 300.0]],
        dtype=np.float64,
    )
    values = finkit.evaluate_panel_formula(
        "MA(CS_RANK(CLOSE), 2)",
        np.array([1, 2, 3], dtype=np.int64),
        ["AAA", "BBB", "CCC"],
        {"close": np.ascontiguousarray(close)},
    )

    assert values.shape == (3, 3)
    assert np.isnan(values[0]).all()
    np.testing.assert_allclose(values[1:], [[0.0, 0.5, 1.0], [0.0, 0.5, 1.0]])


def test_unknown_library_names_are_rejected():
    with pytest.raises(ValueError) as error:
        finkit.factor_library("no-such-library")
    assert "alpha158" in str(error.value)


def test_the_expression_is_exposed_for_audit():
    library = finkit.factor_library("alpha158")

    # The expression is the specification: it is what a reader checks against
    # Qlib's published definition. A binding that dropped it would make the
    # library unverifiable from Python.
    assert library.expression("MA20") == "MA(CLOSE, 20)/CLOSE"
    # ...and dependencies are lower-case, matching the `evaluate` keywords.
    assert library.dependencies("MA20") == ["close"]


def test_dependencies_are_passable_back_as_keywords():
    """Whatever `dependencies()` returns must be a valid `evaluate` keyword."""
    library = finkit.factor_library("alpha158")
    market = _market()
    keywords = set(finkit.factor_library_series_names())

    for name in library.names():
        for dependency in library.dependencies(name):
            assert dependency in keywords, (
                f"{name} declares `{dependency}`, which is not an `evaluate` keyword; "
                "a caller following `dependencies()` could not call `evaluate`"
            )


def test_evaluate_matches_a_hand_computed_moving_average():
    library = finkit.factor_library("alpha158")
    market = _market()

    values = library.evaluate("MA20", **market)

    assert isinstance(values, np.ndarray)
    assert values.dtype == np.float64
    assert values.shape == market["close"].shape

    # Alpha158's `MA` factor is `Mean($close, 20) / $close` — a ratio, not the
    # moving average itself. Asserting the ratio rather than the mean is what
    # pins the definition; a binding that returned `Mean(close, 20)` would look
    # like a plausible moving average and be wrong.
    #
    # finkit reports `NaN` until the window is full, so the first finite value is
    # at index 19 and it must equal the mean of the first 20 closes, divided by
    # the close at that bar.
    assert np.isnan(values[:19]).all()
    expected = market["close"][:20].mean() / market["close"][19]
    assert values[19] == pytest.approx(expected, rel=1e-12)


def test_missing_dependency_is_named_not_silently_nan():
    """A missing series must raise, not produce an all-NaN column.

    All-`NaN` is indistinguishable from a factor with no signal, so a caller
    would read a plausible result and never learn their input was wrong.
    """
    library = finkit.factor_library("alpha158")
    market = _market()
    del market["close"]

    with pytest.raises(ValueError) as error:
        library.evaluate("MA20", **market)
    assert "close" in str(error.value)


def test_ragged_series_are_rejected():
    library = finkit.factor_library("alpha158")

    with pytest.raises(ValueError):
        library.evaluate("MA20", close=np.arange(64.0), open=np.arange(32.0))


def test_evaluate_all_returns_every_factor_it_can_compute():
    library = finkit.factor_library("alpha158")
    market = _market()

    all_values = library.evaluate_all(**market)

    assert len(all_values) == ALPHA158_FACTORS
    assert all(isinstance(values, np.ndarray) for values in all_values.values())
    # Every factor here reads only OHLCV+vwap, so the sweep is complete.
    assert all(values.shape == market["close"].shape for values in all_values.values())


def test_evaluate_all_is_strict_and_reports_every_missing_dependency():
    library = finkit.factor_library("alpha158")
    missing = library.missing_series_inputs(["CLOSE"])

    assert missing["KMID"] == ["open"]
    assert "MA20" not in missing
    with pytest.raises(ValueError, match="KMID") as error:
        library.evaluate_all(close=_market()["close"])
    assert "open" in str(error.value)

    available_values = library.evaluate_available(close=_market()["close"])

    assert 0 < len(available_values) < ALPHA158_FACTORS
    assert "MA20" in available_values
    # The K-bar block reads OPEN/HIGH/LOW and cannot be computed from close alone.
    assert "KMID" not in available_values


def test_the_registry_is_the_union_of_the_libraries_and_the_demo_factors():
    names = finkit.factor_registry_names()

    assert len(names) == SHIPPED_REGISTRY_FACTORS
    assert len(names) == len(set(names)), "registry names must be unique"
    # Panel-only catalogs are intentionally excluded from this registry.
    for name in ["momentum_5", "MA20"]:
        assert name in names
