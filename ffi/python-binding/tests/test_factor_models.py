"""Public API tests for canonical portfolio factor-return models."""

import numpy as np
import pytest

import finkit


def test_apt_pca_estimates_factors_and_masks_incomplete_dates():
    t = np.arange(48, dtype=np.float64)
    asset = np.arange(8, dtype=np.float64)
    f1 = np.sin(t * 0.19)
    f2 = np.cos(t * 0.13)
    b1 = (asset + 1.0) / 8.0
    b2 = ((asset * 3.0 + 2.0) % 8.0) / 8.0
    returns = 0.01 * asset[None, :] + f1[:, None] * b1 + f2[:, None] * b2
    returns[7, 2] = np.nan

    estimate = finkit.fit_apt_pca(returns, n_factors=2)

    assert estimate["factors"].shape == (48, 2)
    assert estimate["loadings"].shape == (8, 2)
    assert estimate["observations"] == 47
    assert np.isnan(estimate["factors"][7]).all()
    np.testing.assert_allclose(
        estimate["factors"][[0, 1, 2, 3, 4, 5, 6, *range(8, 48)]]
        @ estimate["loadings"].T
        + estimate["asset_means"],
        returns[[0, 1, 2, 3, 4, 5, 6, *range(8, 48)]],
        atol=1e-10,
        rtol=1e-10,
    )


def test_ipca_recovers_characteristic_instrumented_panel():
    n_periods = 72
    n_assets = 48
    t = np.arange(n_periods, dtype=np.float64)[:, None]
    asset = np.arange(n_assets, dtype=np.float64)[None, :]
    characteristics = np.stack(
        [
            np.ones((n_periods, n_assets)),
            np.sin(asset * 0.31) + 0.1 * np.cos(t * 0.09),
            np.cos(asset * 0.23) + 0.05 * np.sin(t * 0.17),
        ],
        axis=2,
    )
    factors = np.stack(
        [
            np.sin(np.arange(n_periods) * 0.25)
            + 0.4 * np.cos(np.arange(n_periods) * 0.07),
            np.cos(np.arange(n_periods) * 0.16)
            + 0.3 * np.sin(np.arange(n_periods) * 0.09),
        ],
        axis=1,
    )
    gamma = np.array([[0.7, 0.2], [0.3, -0.4], [-0.2, 0.5]])
    returns = np.einsum(
        "tnl,lk,tk->tn", characteristics, gamma, factors, optimize=True
    )
    returns[10, 2] = np.nan

    estimate = finkit.fit_ipca(
        np.ascontiguousarray(returns),
        np.ascontiguousarray(characteristics),
        n_factors=2,
        max_iterations=200,
        tolerance=1e-9,
    )

    assert estimate["factors"].shape == (n_periods, 2)
    assert estimate["characteristic_loadings"].shape == (3, 2)
    assert estimate["observations"] == n_periods * n_assets - 1
    assert estimate["converged"]
    assert estimate["residual_sum_squares"] < 1e-12
    assert np.isnan(estimate["residuals"][10, 2])


def _carhart_inputs(size=96):
    index = np.arange(size, dtype=np.float64)
    factors = {
        "mkt_rf": np.sin(index * 0.13) * 0.03,
        "smb": np.cos(index * 0.21) * 0.02,
        "hml": np.sin(index * 0.31 + 0.4) * 0.025,
        "umd": np.cos(index * 0.17 + 0.2) * 0.018,
    }
    excess = (
        0.001
        + 1.2 * factors["mkt_rf"]
        - 0.4 * factors["smb"]
        + 0.7 * factors["hml"]
        + 0.25 * factors["umd"]
    )
    return excess, factors


def test_factor_model_catalog_is_stable_and_alias_resolves():
    assert finkit.available_factor_models() == [
        "fama_french_3",
        "carhart_4",
        "fama_french_5",
        "fama_french_6",
        "hou_xue_zhang_q4",
        "hou_xue_zhang_q5",
        "liu_stambaugh_yuan_ch3",
        "liu_stambaugh_yuan_ch4",
        "pastor_stambaugh_4",
        "pastor_stambaugh_traded_4",
        "stambaugh_yuan_4",
        "dhs_behavioral_3",
        "fung_hsieh_7",
    ]
    model = finkit.factor_model("Carhart4")
    assert model.name == "carhart_4"
    assert model.required_factors == ["mkt_rf", "smb", "hml", "umd"]
    assert finkit.factor_model_catalog()[1]["id"] == "carhart_4"


def test_dhs_behavioral_catalog_and_exposure_fit():
    model = finkit.factor_model("dhs_bf3")
    assert model.name == "dhs_behavioral_3"
    assert model.required_factors == ["mkt_rf", "fin", "pead"]

    index = np.arange(48, dtype=np.float64)
    factors = {
        "mkt_rf": np.sin(index * 0.13) * 0.03,
        "fin": np.cos(index * 0.23) * 0.02,
        "pead": np.sin(index * 0.37 + 0.2) * 0.025,
    }
    excess = 0.001 + 1.1 * factors["mkt_rf"] - 0.35 * factors["fin"] + 0.6 * factors["pead"]
    fit = model.fit(excess, factors)
    assert fit["model"] == "dhs_behavioral_3"
    assert fit["alpha"] == pytest.approx(0.001, abs=1e-11)
    assert fit["exposures"] == pytest.approx({"mkt_rf": 1.1, "fin": -0.35, "pead": 0.6}, abs=1e-10)


def test_pastor_stambaugh_models_use_distinct_liquidity_series():
    nontraded = finkit.factor_model("PS4")
    traded = finkit.factor_model("PS4 traded")

    assert nontraded.name == "pastor_stambaugh_4"
    assert nontraded.required_factors == ["mkt", "smb", "hml", "liq_ps"]
    assert traded.name == "pastor_stambaugh_traded_4"
    assert traded.required_factors == ["mkt", "smb", "hml", "liq_ps_traded"]


def test_chinese_ch3_ch4_catalog_and_exposure_fit():
    ch3 = finkit.factor_model("CH3")
    ch4 = finkit.factor_model("CH4")

    assert ch3.name == "liu_stambaugh_yuan_ch3"
    assert ch3.required_factors == ["mkt", "smb", "vmg"]
    assert ch4.name == "liu_stambaugh_yuan_ch4"
    assert ch4.required_factors == ["mkt", "smb", "vmg", "pmo"]

    index = np.arange(64, dtype=np.float64)
    factors = {
        "mkt": np.sin(index * 0.13) * 0.03,
        "smb": np.cos(index * 0.21) * 0.02,
        "vmg": np.sin(index * 0.31 + 0.4) * 0.025,
        "pmo": np.cos(index * 0.17 + 0.2) * 0.018,
    }
    coefficients = {"mkt": 1.1, "smb": -0.3, "vmg": 0.6, "pmo": 0.25}
    excess = 0.001 + sum(factors[name] * weight for name, weight in coefficients.items())
    fit = ch4.fit(excess, factors)

    assert fit["model"] == "liu_stambaugh_yuan_ch4"
    assert fit["alpha"] == pytest.approx(0.001, abs=1e-11)
    assert fit["exposures"] == pytest.approx(coefficients, abs=1e-10)


def test_fung_hsieh_catalog_and_exposure_fit():
    index = np.arange(128, dtype=np.float64)
    names = ["snprf", "scmlc", "bd10ret", "baamtsy", "ptfsbd", "ptfsfx", "ptfscom"]
    factors = {
        name: np.sin(index * (0.07 + position * 0.031) + position * 0.4)
        + np.cos(index * (0.11 + position * 0.017)) * 0.3
        for position, name in enumerate(names)
    }
    coefficients = np.array([0.7, -0.3, 0.4, 0.2, 0.5, -0.6, 0.15])
    excess = 0.001 + sum(
        factors[name] * coefficient
        for name, coefficient in zip(names, coefficients)
    )

    model = finkit.factor_model("fh7")
    fit = model.fit(excess, factors)

    assert model.name == "fung_hsieh_7"
    assert model.required_factors == names
    assert fit["model"] == "fung_hsieh_7"
    assert fit["alpha"] == pytest.approx(0.001, abs=1e-11)
    assert [fit["exposures"][name] for name in names] == pytest.approx(
        coefficients, abs=1e-10
    )
    assert fit["r_squared"] > 0.999999999


def test_carhart_fit_recovers_known_exposures():
    asset_excess_returns, factor_returns = _carhart_inputs()
    fit = finkit.factor_model("carhart4").fit(asset_excess_returns, factor_returns)
    assert fit["model"] == "carhart_4"
    assert fit["observations"] == asset_excess_returns.size
    assert fit["alpha"] == pytest.approx(0.001, abs=1e-12)
    assert fit["exposures"] == pytest.approx(
        {"mkt_rf": 1.2, "smb": -0.4, "hml": 0.7, "umd": 0.25}, abs=1e-10
    )
    assert fit["r_squared"] > 0.999999999
    np.testing.assert_allclose(fit["residuals"], 0.0, atol=1e-12)


def test_factor_fit_reports_missing_and_extra_columns():
    asset_excess_returns, factor_returns = _carhart_inputs()
    missing = dict(factor_returns)
    missing.pop("umd")
    with pytest.raises(ValueError, match="missing required factor return `umd`"):
        finkit.factor_model("carhart4").fit(asset_excess_returns, missing)

    extra = dict(factor_returns, junk=np.ones_like(asset_excess_returns))
    with pytest.raises(ValueError, match="unexpected factor return `junk`"):
        finkit.factor_model("carhart4").fit(asset_excess_returns, extra)


def test_factor_fit_omits_rows_with_nonfinite_observations():
    asset_excess_returns, factor_returns = _carhart_inputs()
    asset_excess_returns = asset_excess_returns.copy()
    asset_excess_returns[3] = np.nan
    fit = finkit.factor_model("carhart4").fit(asset_excess_returns, factor_returns)
    assert fit["observations"] == asset_excess_returns.size - 1
    assert np.isnan(fit["residuals"][3])


def test_unknown_factor_model_is_rejected():
    with pytest.raises(ValueError, match="unknown factor model"):
        finkit.factor_model("not-a-model")


def test_custom_factor_exposure_fit_supports_user_licensed_factor_names():
    market = np.array([0.01, 0.02, -0.01, 0.03, 0.00, 0.04], dtype=np.float64)
    industry = np.array([0.02, -0.01, 0.03, 0.01, -0.02, 0.00], dtype=np.float64)
    returns = 0.001 + 1.2 * market - 0.4 * industry

    fit = finkit.fit_factor_exposures(
        returns,
        {"MKT_US": market, "industry_energy": industry},
    )

    assert fit["model"] == "custom"
    assert fit["alpha"] == pytest.approx(0.001)
    assert fit["exposures"]["mkt_us"] == pytest.approx(1.2)
    assert fit["exposures"]["industry_energy"] == pytest.approx(-0.4)
    assert fit["r_squared"] > 0.999999999
