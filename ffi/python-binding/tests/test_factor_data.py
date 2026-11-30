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
