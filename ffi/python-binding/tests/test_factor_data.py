from __future__ import annotations

import sys
from types import SimpleNamespace

import pytest

import finkit


def test_openap_adapter_pins_revision_and_delegates(monkeypatch):
    calls = []

    class Client:
        def __init__(self, *args, **kwargs):
            calls.append((args, kwargs))

        def dl_signal_doc(self, backend):
            return ("catalog", backend)

        def list_port(self):
            return ["op", "deciles_ew"]

        def dl_signal(self, backend, names):
            return ("signals", backend, names)

        def dl_all_signals(self, backend):
            return ("all_signals", backend)

        def dl_port(self, portfolio, backend, predictors):
            return ("portfolio", portfolio, backend, predictors)

    monkeypatch.setitem(sys.modules, "openassetpricing", SimpleNamespace(OpenAP=Client))
    source = finkit.openap_source(revision="Data-Release-2026.10")

    assert calls == [((), {"hf_revision": "Data-Release-2026.10"})]
    assert source.catalog("polars") == ("catalog", "polars")
    assert source.list_portfolios() == ["op", "deciles_ew"]
    assert source.signals("BM") == ("signals", "pandas", ["BM"])
    assert source.signals() == ("all_signals", "pandas")
    assert source.portfolio_returns("nyse", predictors="BM") == (
        "portfolio",
        "nyse",
        "pandas",
        ["BM"],
    )


def test_openap_adapter_rejects_two_release_pins():
    with pytest.raises(ValueError, match="either release or revision"):
        finkit.OpenAPSource(202610, revision="Data-Release-2026.10")


def test_local_factor_dataset_readers_attach_source_metadata(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "factors.csv"
    path.write_text("date,mkt_rf,smb\n202601,1.0,2.0\n", encoding="utf-8")

    table = finkit.load_french_factor_data(path, as_of="2026-11-27")

    assert list(table.columns) == ["date", "mkt_rf", "smb"]
    assert table.attrs["finkit_factor_dataset"] == {
        "source": "Kenneth R. French Data Library",
        "as_of": "2026-11-27",
    }


def test_aqr_named_dataset_loader_records_versioned_contract_without_rescaling(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "aqr_qmj.csv"
    path.write_text("date,qmj,rmw\n202601,0.31,-0.08\n", encoding="utf-8")

    table = finkit.load_aqr_factor_data(
        path,
        dataset_id="QMJ_FACTORS_MONTHLY",
        vintage="download-2026-12-04",
        frequency="Monthly",
        source_units="percent",
        as_of="2026-12-04",
    )

    assert table.loc[0, "qmj"] == pytest.approx(0.31)
    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["dataset_id"] == "qmj_factors_monthly"
    assert metadata["dataset_name"] == "Quality Minus Junk: Factors, Monthly"
    assert metadata["dataset_kind"] == "published_factor_returns"
    assert metadata["vintage"] == "download-2026-12-04"
    assert metadata["frequency"] == "monthly"
    assert metadata["source_units"] == "percent"
    assert metadata["values_rescaled"] is False
    assert metadata["series_status"].startswith("research/hypothetical")
    assert metadata["source_url"].endswith("Quality-Minus-Junk-Factors-Monthly")
    assert metadata["as_of"] == "2026-12-04"


def test_aqr_named_dataset_loader_requires_known_id_and_explicit_measurement_basis(tmp_path):
    path = tmp_path / "aqr.csv"
    path.write_text("date,value\n202601,0.1\n", encoding="utf-8")
    with pytest.raises(ValueError, match="unsupported AQR dataset_id"):
        finkit.load_aqr_factor_data(
            path,
            dataset_id="unknown",
            vintage="v1",
            frequency="monthly",
            source_units="percent",
        )
    with pytest.raises(ValueError, match="vintage must be a non-empty string"):
        finkit.load_aqr_factor_data(
            path,
            dataset_id="bab_equity_factors_monthly",
            vintage=" ",
            frequency="monthly",
            source_units="percent",
        )


def test_fixed_income_loader_pins_family_vintage_frequency_and_units(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "bond_factors.csv"
    path.write_text("month,term,default\n196301,0.72,0.41\n", encoding="utf-8")

    table = finkit.load_fixed_income_factor_data(
        path,
        factor_family="fama_french_term_default",
        vintage="french-2026-10",
        frequency="monthly",
        source_units="percent",
        as_of="2026-11",
    )

    assert table.loc[0, "term"] == pytest.approx(0.72)
    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["dataset_kind"] == "fixed_income_factor_or_predictor_series"
    assert metadata["factor_family"] == "fama_french_term_default"
    assert metadata["vintage"] == "french-2026-10"
    assert metadata["frequency"] == "monthly"
    assert metadata["source_units"] == "percent"
    assert metadata["values_rescaled"] is False


def test_fixed_income_loader_rejects_unknown_family_and_unpinned_vintage(tmp_path):
    path = tmp_path / "bond.csv"
    path.write_text("month,value\n196301,0.1\n", encoding="utf-8")
    with pytest.raises(ValueError, match="unsupported fixed-income factor_family"):
        finkit.load_fixed_income_factor_data(path, factor_family="unknown", vintage="v1")
    with pytest.raises(ValueError, match="vintage must be a non-empty string"):
        finkit.load_fixed_income_factor_data(
            path, factor_family="cochrane_piazzesi", vintage=" "
        )


def test_option_factor_loader_requires_and_records_methodology(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "option_factors.csv"
    path.write_text("date,vrp\n2026-01-02,0.03\n", encoding="utf-8")

    table = finkit.load_option_factor_data(
        path,
        factor_kind="variance_risk_premium",
        revision="caller-surface-v2",
        frequency="daily",
        maturity_rule="constant 30-day maturity",
        surface_convention="model-free implied variance, interpolated in log maturity",
        realized_variance_method="sum of 5-minute squared returns",
        underlying_universe="SPX options",
        source_units="variance points squared",
    )

    assert table.loc[0, "vrp"] == pytest.approx(0.03)
    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["dataset_kind"] == "option_factor_inputs"
    assert metadata["factor_kind"] == "variance_risk_premium"
    assert metadata["revision"] == "caller-surface-v2"
    assert metadata["maturity_rule"] == "constant 30-day maturity"
    assert metadata["realized_variance_method"] == "sum of 5-minute squared returns"
    assert metadata["underlying_universe"] == "SPX options"
    assert metadata["values_rescaled"] is False


def test_option_factor_loader_rejects_missing_construction_conventions(tmp_path):
    path = tmp_path / "option.csv"
    path.write_text("date,value\n2026-01-02,0.1\n", encoding="utf-8")
    with pytest.raises(ValueError, match="surface_convention is required"):
        finkit.load_option_factor_data(
            path,
            factor_kind="risk_neutral_skew",
            revision="v1",
            maturity_rule="constant 30-day maturity",
        )
    with pytest.raises(ValueError, match="realized_variance_method is required"):
        finkit.load_option_factor_data(
            path,
            factor_kind="variance_risk_premium",
            revision="v1",
            maturity_rule="constant 30-day maturity",
            surface_convention="model-free variance",
        )


def test_catalog_lists_fixed_income_and_option_factor_sources():
    entries = finkit.factor_catalog()["entries"]
    by_name = {entry["name"]: entry for entry in entries if entry["kind"] == "dataset_connector"}

    assert by_name["fixed_income"]["api"] == "load_fixed_income_factor_data"
    assert "cochrane_piazzesi" in by_name["fixed_income"]["supported_families"]
    assert by_name["options"]["api"] == "load_option_factor_data"
    assert "variance_risk_premium" in by_name["options"]["supported_families"]


def test_catalog_lists_named_aqr_factor_datasets():
    entries = finkit.factor_catalog()["entries"]
    by_name = {entry["name"]: entry for entry in entries if entry["kind"] == "dataset_connector"}

    assert by_name["aqr"]["api"] == "load_aqr_factor_data"
    assert by_name["aqr"]["generic_api"] == "load_aqr_dataset"
    datasets = {
        entry["id"]: entry for entry in by_name["aqr"]["supported_datasets"]
    }
    assert "qmj_factors_monthly" in datasets
    assert "tsmom_factors_monthly" in datasets
    assert "century_factor_premia_monthly" in datasets
    assert datasets["qmj_factors_monthly"]["source"].endswith(
        "Quality-Minus-Junk-Factors-Monthly"
    )
    assert datasets["commodities_long_run_index_levels_monthly"]["dataset_kind"] == (
        "commodity_index_levels_and_return_components"
    )
    assert "AQR/S&P index rights" in datasets["momentum_indices_monthly"]["rights_status"]


def test_aqr_momentum_index_reader_exposes_source_rights_note(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "aqr_index.csv"
    path.write_text("date,index_return\n202601,0.4\n", encoding="utf-8")

    table = finkit.load_aqr_factor_data(
        path,
        dataset_id="momentum_indices_monthly",
        vintage="2026-10",
        frequency="monthly",
        source_units="index points",
    )

    metadata = table.attrs["finkit_factor_dataset"]
    assert "AQR/S&P index rights" in metadata["rights_status"]
    assert metadata["dataset_kind"] == "published_index_series"
    assert metadata["series_status"].startswith("AQR/S&P-maintained")


def test_jkp_loader_marks_public_data_license_and_revision(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "jkp-factors.csv"
    path.write_text("date,mkt_rf,bm\n202601,1.0,2.0\n", encoding="utf-8")

    table = finkit.load_jkp_dataset(
        path, dataset_kind="factor_returns", revision="2026-10", as_of="2026-11-27"
    )

    assert list(table.columns) == ["date", "mkt_rf", "bm"]
    assert table.attrs["finkit_factor_dataset"] == {
        "source": "Jensen–Kelly–Pedersen Global Factor Data",
        "as_of": "2026-11-27",
        "dataset_kind": "factor_returns",
        "data_license": "CC BY-NC 4.0",
        "commercial_use": False,
        "revision": "2026-10",
    }


def test_jkp_loader_does_not_assume_public_license_for_wrds_data(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "jkp-stock.csv"
    path.write_text("date,permno,ret\n202601,1,0.01\n", encoding="utf-8")

    table = finkit.load_jkp_dataset(path, dataset_kind="stock_returns")

    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["data_license"] == "WRDS/vendor terms; verify the source license"
    assert metadata["commercial_use"] is None

    published = finkit.load_jkp_dataset(
        path, dataset_kind="stock_returns", data_license="CC BY-NC 4.0"
    )
    assert published.attrs["finkit_factor_dataset"]["commercial_use"] is False


def test_jkp_loader_rejects_unknown_dataset_kind(tmp_path):
    path = tmp_path / "jkp.csv"
    path.write_text("date,x\n202601,1\n", encoding="utf-8")
    with pytest.raises(ValueError, match="unsupported JKP dataset_kind"):
        finkit.load_jkp_dataset(path, dataset_kind="unrecognized")


def test_hxz_factor_loader_tracks_q5_revision_units_and_frequency(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "q5_factors_monthly.csv"
    path.write_text("month,mkt,me,ia,roe,eg\n196701,0.12,0.03,0.04,0.05,0.06\n", encoding="utf-8")

    table = finkit.load_hxz_factor_data(
        path, model="q5", frequency="monthly", revision="2025-02", as_of="2024-12"
    )

    assert list(table.columns) == ["month", "mkt", "me", "ia", "roe", "eg"]
    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["factor_model"] == "q5"
    assert metadata["frequency"] == "monthly"
    assert metadata["source_units"] == "percent"
    assert metadata["values_rescaled"] is False
    assert metadata["revision"] == "2025-02"
    assert metadata["as_of"] == "2024-12"


def test_hxz_factor_loader_rejects_unknown_model(tmp_path):
    path = tmp_path / "q.csv"
    path.write_text("month,mkt\n196701,0.1\n", encoding="utf-8")
    with pytest.raises(ValueError, match="model must be 'q' or 'q5'"):
        finkit.load_hxz_factor_data(path, model="q6")


def test_goyal_welch_loader_preserves_market_predictor_vintage_and_units(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "predictor_data.csv"
    path.write_text("date,dp,dy,infl\n202601,0.03,0.02,0.01\n", encoding="utf-8")

    table = finkit.load_goyal_welch_predictors(
        path, vintage="author-update-2026-10", as_of="2026-11"
    )

    assert table.loc[0, "dp"] == pytest.approx(0.03)
    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["dataset_kind"] == "market_premium_time_series_predictors"
    assert metadata["frequency"] == "monthly"
    assert metadata["vintage"] == "author-update-2026-10"
    assert metadata["original_2008_monthly_predictor_count"] == 14
    assert metadata["values_rescaled"] is False
    assert metadata["as_of"] == "2026-11"


def test_goyal_welch_loader_requires_a_vintage(tmp_path):
    path = tmp_path / "predictors.csv"
    path.write_text("date,dp\n202601,0.03\n", encoding="utf-8")
    with pytest.raises(ValueError, match="vintage must be a non-empty string"):
        finkit.load_goyal_welch_predictors(path, vintage=" ")


def test_dgtw_loader_marks_dataset_kind_and_data_entitlement(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "dgtw_returns.csv"
    path.write_text("year,size,bm,mom,return\n1975,1,1,1,0.01\n", encoding="utf-8")

    table = finkit.load_dgtw_dataset(
        path, dataset_kind="benchmark_returns", revision="2013-10", as_of="2012-06"
    )

    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["dataset_kind"] == "benchmark_returns"
    assert "lawful CRSP/Compustat" in metadata["data_license"]
    assert metadata["revision"] == "2013-10"
    assert metadata["source_scope"].endswith("1975–2012")


def test_dgtw_loader_rejects_unknown_dataset_kind(tmp_path):
    path = tmp_path / "dgtw.csv"
    path.write_text("x\n1\n", encoding="utf-8")
    with pytest.raises(ValueError, match="unsupported DGTW dataset_kind"):
        finkit.load_dgtw_dataset(path, dataset_kind="raw_signal")


def test_china_global_q_loader_reads_selected_local_workbook_and_tags_provenance(
    tmp_path, monkeypatch
):
    pandas = pytest.importorskip("pandas")
    from zipfile import ZipFile

    archive_path = tmp_path / "momentum_monthly_2023.zip"
    with ZipFile(archive_path, "w") as archive:
        archive.writestr("sue_q_1.xlsx", b"test workbook one")
        archive.writestr("sue_q_3.xlsx", b"test workbook three")

    def read_excel(payload, *, sheet_name, **options):
        assert payload.read() == b"test workbook one"
        assert sheet_name == 0
        assert options == {}
        return pandas.DataFrame({"month": ["2000-01"], "q1": [1.0], "q5": [2.0]})

    monkeypatch.setattr(pandas, "read_excel", read_excel)
    tables = finkit.load_china_global_q_dataset(
        archive_path, category="momentum", anomaly="sue_q_1"
    )

    assert list(tables) == ["momentum/sue_q_1"]
    assert list(tables["momentum/sue_q_1"].columns) == ["month", "q1", "q5"]
    metadata = tables["momentum/sue_q_1"].attrs["finkit_factor_dataset"]
    assert metadata["data_kind"] == "published_anomaly_portfolio_returns"
    assert metadata["category_anomaly_count"] == 45
    assert metadata["portfolio_sort"] == "one-way quintile (1×5)"
    assert metadata["weighting"] == "Mainboard value-weighted"
    assert metadata["data_through"] == "2023-12"
    assert metadata["units"] == "source units; not rescaled"


def test_china_global_q_loader_requires_an_explicit_category_for_one_file(tmp_path):
    path = tmp_path / "momentum_monthly_2023.zip"
    path.write_bytes(b"not opened")
    with pytest.raises(ValueError, match="category is required"):
        finkit.load_china_global_q_dataset(path)


def test_pastor_stambaugh_reader_parses_official_text_and_missing_sentinel(tmp_path):
    pytest.importorskip("pandas")
    path = tmp_path / "liq_data.txt"
    path.write_text(
        "% LIQUIDITY FACTORS OF PASTOR AND STAMBAUGH\n"
        "% Month Agg Liq Innov Liq Traded Liq\n"
        "196208 -0.01753789 0.00425841 -99\n"
        "196209 -0.00415731 0.01112344 -99\n"
        "196801 -0.02725374 0.00499155 -0.02725374\n",
        encoding="utf-8",
    )

    table = finkit.load_pastor_stambaugh_dataset(path)

    assert list(table.columns) == [
        "month",
        "liquidity_level",
        "liq_ps",
        "liq_ps_traded",
    ]
    assert str(table.loc[0, "month"].date()) == "1962-08-01"
    assert table.loc[0, "liq_ps"] == pytest.approx(0.00425841)
    assert table["liq_ps_traded"].iloc[:2].isna().all()
    assert table.loc[2, "liq_ps_traded"] == pytest.approx(-0.02725374)
    metadata = table.attrs["finkit_factor_dataset"]
    assert metadata["data_through"] == "2025-12"
    assert metadata["frequency"] == "monthly"
    assert metadata["units"] == "source units; values are not rescaled"
    assert metadata["missing_sentinel"] == {"liq_ps_traded": -99}
    assert metadata["source_url"].endswith("liq_data_1962_2025.txt")
    assert metadata["data_page_url"] == (
        "https://faculty.chicagobooth.edu/lubos-pastor/data"
    )


def test_read_factor_dataset_rejects_unknown_format(tmp_path):
    path = tmp_path / "factor.bin"
    path.write_bytes(b"data")
    with pytest.raises(ValueError, match="unsupported factor dataset format"):
        finkit.read_factor_dataset(path)


def test_experimental_factor_notices_are_packaged_and_match_repository_docs():
    from pathlib import Path

    package_dir = Path(finkit.__file__).resolve().parent
    repo_root = Path(__file__).resolve().parents[3]
    for name in ("NOTICE-WQ101.md", "NOTICE-GTJA-ALPHA191.md"):
        assert (package_dir / name).read_text(encoding="utf-8") == (
            repo_root / "docs" / name
        ).read_text(encoding="utf-8")
