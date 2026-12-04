"""Optional adapters for published factor datasets and research predictors.

Finkit does not bundle upstream datasets. OpenAP uses its separately installed
client; the other source-specific adapters read local files selected by the
caller and attach provenance, revision, and terms metadata where known.
"""

from __future__ import annotations

from io import BytesIO
from importlib import import_module
from pathlib import Path
from typing import Any, Mapping, Optional, Sequence, Union
from zipfile import ZipFile


class OpenAPSource:
    """A thin, version-pinnable adapter to the OpenAP upstream data client.

    Install the upstream ``openassetpricing`` package separately. Its license
    and the OpenAP dataset license differ from Finkit's; Finkit vendors neither.
    """

    def __init__(
        self,
        release: Optional[Union[int, str]] = None,
        *,
        revision: Optional[str] = None,
    ) -> None:
        if release is not None and revision is not None:
            raise ValueError("provide either release or revision, not both")
        try:
            upstream = import_module("openassetpricing")
        except ImportError as exc:
            raise ImportError(
                "OpenAP support requires the separately licensed upstream package; "
                "install it with `python -m pip install openassetpricing`."
            ) from exc

        if revision is not None:
            self._client = upstream.OpenAP(hf_revision=revision)
            self.release = revision
        elif release is not None:
            release_id = str(release).replace(".", "")
            if not release_id.isdigit():
                raise ValueError("release must be a YYYYMM integer or string")
            self._client = upstream.OpenAP(int(release_id))
            self.release = release_id
        else:
            self._client = upstream.OpenAP()
            self.release = None

    def catalog(self, backend: str = "pandas") -> Any:
        """Return the upstream signal documentation table."""
        return self._client.dl_signal_doc(backend)

    def list_portfolios(self) -> Any:
        """Return portfolio families available in the selected release."""
        return self._client.list_port()

    def signals(
        self,
        names: Optional[Union[str, Sequence[str]]] = None,
        *,
        backend: str = "pandas",
    ) -> Any:
        """Download selected firm characteristics or the full signed panel.

        With ``names=None``, the upstream client downloads all available
        characteristics and applies its signed convention. For selected names,
        upstream ``dl_signal`` semantics are preserved.
        """
        if names is None:
            return self._client.dl_all_signals(backend)
        selected = [names] if isinstance(names, str) else list(names)
        return self._client.dl_signal(backend, selected)

    def portfolio_returns(
        self,
        portfolio: str = "op",
        *,
        predictors: Optional[Union[str, Sequence[str]]] = None,
        backend: str = "pandas",
    ) -> Any:
        """Download portfolio returns from the pinned OpenAP release."""
        selected = (
            None
            if predictors is None
            else [predictors]
            if isinstance(predictors, str)
            else list(predictors)
        )
        return self._client.dl_port(portfolio, backend, selected)


def openap_source(
    release: Optional[Union[int, str]] = None, *, revision: Optional[str] = None
) -> OpenAPSource:
    """Create an OpenAP source, optionally pinned to a release or HF revision."""
    return OpenAPSource(release, revision=revision)


def read_factor_dataset(
    path: Union[str, Path],
    *,
    sheet_name: Any = 0,
    source: Optional[str] = None,
    as_of: Optional[str] = None,
    **read_options: Any,
) -> Any:
    """Read a caller-downloaded CSV, ZIP, Excel, Parquet, or Feather table.

    ``read_options`` are passed to the corresponding pandas reader, which lets
    callers handle source-specific headers and date formats without Finkit
    guessing factor semantics or return units.
    """
    file_path = Path(path)
    suffix = file_path.suffix.lower()
    supported = {
        ".csv",
        ".txt",
        ".zip",
        ".gz",
        ".xlsx",
        ".xls",
        ".parquet",
        ".pq",
        ".feather",
        ".ftr",
    }
    if suffix not in supported:
        raise ValueError(
            f"unsupported factor dataset format {suffix!r}; "
            "use CSV, ZIP, Excel, Parquet, or Feather"
        )

    try:
        pandas = import_module("pandas")
    except ImportError as exc:
        raise ImportError(
            "reading local factor tables requires pandas; install `qx-finkit[pandas]`."
        ) from exc

    if suffix in {".csv", ".txt", ".zip", ".gz"}:
        table = pandas.read_csv(file_path, **read_options)
    elif suffix in {".xlsx", ".xls"}:
        table = pandas.read_excel(file_path, sheet_name=sheet_name, **read_options)
    elif suffix in {".parquet", ".pq"}:
        table = pandas.read_parquet(file_path, **read_options)
    elif suffix in {".feather", ".ftr"}:
        table = pandas.read_feather(file_path, **read_options)
    metadata = dict(table.attrs.get("finkit_factor_dataset", {}))
    if source is not None:
        metadata["source"] = source
    if as_of is not None:
        metadata["as_of"] = as_of
    table.attrs["finkit_factor_dataset"] = metadata
    return table


def load_aqr_dataset(
    path: Union[str, Path], *, sheet_name: Any = 0, as_of: Optional[str] = None, **options: Any
) -> Any:
    """Read a caller-downloaded AQR workbook and retain its source metadata."""
    return read_factor_dataset(
        path,
        sheet_name=sheet_name,
        source="AQR Capital Management Data Library",
        as_of=as_of,
        **options,
    )


_AQR_DATASETS = {
    "bab_equity_factors_daily": {
        "name": "Betting Against Beta: Equity Factors, Daily",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical long-short factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Betting-Against-Beta-Equity-Factors-Daily",
    },
    "bab_equity_factors_monthly": {
        "name": "Betting Against Beta: Equity Factors, Monthly",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical long-short factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Betting-Against-Beta-Equity-Factors-Monthly",
    },
    "qmj_factors_daily": {
        "name": "Quality Minus Junk: Factors, Daily",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical long-short factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Quality-Minus-Junk-Factors-Daily",
    },
    "qmj_factors_monthly": {
        "name": "Quality Minus Junk: Factors, Monthly",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical long-short factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Quality-Minus-Junk-Factors-Monthly",
    },
    "hml_devil_factors_daily": {
        "name": "The Devil in HML's Details: Factors, Daily",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical long-short factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/The-Devil-in-HMLs-Details-Factors-Daily",
    },
    "vme_factors_monthly": {
        "name": "Value and Momentum Everywhere: Factors, Monthly",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Value-and-Momentum-Everywhere-Factors-Monthly",
    },
    "tsmom_factors_monthly": {
        "name": "Time Series Momentum: Factors, Monthly",
        "dataset_kind": "published_factor_returns",
        "series_status": "research/hypothetical long-short factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Factors-Monthly",
    },
    "momentum_indices_monthly": {
        "name": "AQR Momentum Indices, Monthly",
        "dataset_kind": "published_index_series",
        "series_status": "AQR/S&P-maintained index reference series; not an investable fund return",
        "source_url": "https://www.aqr.com/Insights/Datasets/Momentum-Indices-Monthly",
        "rights_status": "AQR/S&P index rights and source terms apply; verify before redistribution",
    },
    "century_factor_premia_monthly": {
        "name": "How Do Factor Premia Vary Over Time? A Century of Evidence, Factor Data Monthly",
        "dataset_kind": "published_cross_asset_factor_returns",
        "series_status": "research/hypothetical factor portfolio returns; not live fund returns",
        "source_url": "https://www.aqr.com/Insights/Datasets/Century-of-Factor-Premia-Monthly",
    },
    "commodities_long_run_index_levels_monthly": {
        "name": "Commodities for the Long Run: Index Level Data, Monthly",
        "dataset_kind": "commodity_index_levels_and_return_components",
        "series_status": "published commodity futures index levels and return components",
        "source_url": "https://www.aqr.com/Insights/Datasets/Commodities-for-the-Long-Run-Index-Level-Data-Monthly",
    },
}


def load_aqr_factor_data(
    path: Union[str, Path],
    *,
    dataset_id: str,
    vintage: str,
    frequency: str,
    source_units: str,
    as_of: Optional[str] = None,
    data_license: Optional[str] = None,
    sheet_name: Any = 0,
    **options: Any,
) -> Any:
    """Read a named caller-downloaded AQR factor dataset or research series.

    Dataset identity and measurement conventions are explicit so a table can
    be traced to an AQR research series without guessing units or rescaling
    returns. The source file and its dataset-specific terms remain caller-owned.
    """
    key = dataset_id.strip().lower()
    if key not in _AQR_DATASETS:
        allowed = ", ".join(sorted(_AQR_DATASETS))
        raise ValueError(f"unsupported AQR dataset_id {dataset_id!r}; choose one of: {allowed}")
    if not vintage.strip():
        raise ValueError("vintage must be a non-empty string")
    if not frequency.strip():
        raise ValueError("frequency must be a non-empty string")
    if not source_units.strip():
        raise ValueError("source_units must be a non-empty string")

    table = load_aqr_dataset(
        path, sheet_name=sheet_name, as_of=as_of, **options
    )
    table.attrs["finkit_factor_dataset"].update(
        {
            "dataset_kind": _AQR_DATASETS[key]["dataset_kind"],
            "dataset_id": key,
            "dataset_name": _AQR_DATASETS[key]["name"],
            "vintage": vintage.strip(),
            "frequency": frequency.strip().lower(),
            "source_units": source_units.strip(),
            "data_license": data_license
            or "AQR dataset-specific terms apply; verify current source conditions",
            "source_url": _AQR_DATASETS[key]["source_url"],
            "series_status": _AQR_DATASETS[key]["series_status"],
            "values_rescaled": False,
        }
    )
    if "rights_status" in _AQR_DATASETS[key]:
        table.attrs["finkit_factor_dataset"]["rights_status"] = _AQR_DATASETS[key][
            "rights_status"
        ]
    return table


def load_french_factor_data(
    path: Union[str, Path], *, as_of: Optional[str] = None, **options: Any
) -> Any:
    """Read a caller-downloaded Ken French Data Library CSV or ZIP file."""
    return read_factor_dataset(
        path,
        source="Kenneth R. French Data Library",
        as_of=as_of,
        **options,
    )


_FIXED_INCOME_SOURCES = {
    "fama_french_term_default": (
        "Kenneth R. French Data Library",
        "https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html",
    ),
    "cochrane_piazzesi": (
        "Cochrane–Piazzesi bond risk premium data",
        "https://doi.org/10.1257/0002828053828581",
    ),
    "ludvigson_ng": (
        "Ludvigson–Ng macroeconomic bond-factor data",
        "https://www.nber.org/papers/w15188",
    ),
    "adrian_crump_moench": (
        "Federal Reserve Bank of New York term-premium data",
        "https://www.newyorkfed.org/research/data_indicators/term-premia-tabs",
    ),
}


def load_fixed_income_factor_data(
    path: Union[str, Path],
    *,
    factor_family: str,
    vintage: str,
    frequency: str = "monthly",
    as_of: Optional[str] = None,
    source_units: Optional[str] = None,
    data_license: Optional[str] = None,
    sheet_name: Any = 0,
    **options: Any,
) -> Any:
    """Read a version-pinned fixed-income factor or predictor table.

    This adapter covers published factor/predictor tables. It does not estimate
    bond risk premia from yield curves or recreate the source portfolios.
    Values and units are preserved as provided by the caller.
    """
    family = factor_family.strip().lower()
    if family not in _FIXED_INCOME_SOURCES:
        allowed = ", ".join(sorted(_FIXED_INCOME_SOURCES))
        raise ValueError(
            f"unsupported fixed-income factor_family {factor_family!r}; choose one of: {allowed}"
        )
    if not vintage.strip():
        raise ValueError("vintage must be a non-empty string")
    if not frequency.strip():
        raise ValueError("frequency must be a non-empty string")

    source_name, source_url = _FIXED_INCOME_SOURCES[family]
    table = read_factor_dataset(
        path,
        sheet_name=sheet_name,
        source=source_name,
        as_of=as_of,
        **options,
    )
    metadata = table.attrs["finkit_factor_dataset"]
    metadata.update(
        {
            "dataset_kind": "fixed_income_factor_or_predictor_series",
            "factor_family": family,
            "vintage": vintage.strip(),
            "frequency": frequency.strip().lower(),
            "source_units": source_units or "source units; not rescaled",
            "data_license": data_license or "Caller supplies the file; verify source terms",
            "source_url": source_url,
            "values_rescaled": False,
        }
    )
    return table


_OPTION_FACTOR_KINDS = {
    "variance_risk_premium",
    "risk_neutral_skew",
    "risk_neutral_kurtosis",
    "option_returns",
}


def load_option_factor_data(
    path: Union[str, Path],
    *,
    factor_kind: str,
    revision: str,
    frequency: str = "daily",
    maturity_rule: str,
    surface_convention: Optional[str] = None,
    realized_variance_method: Optional[str] = None,
    underlying_universe: Optional[str] = None,
    as_of: Optional[str] = None,
    source: Optional[str] = None,
    source_units: Optional[str] = None,
    data_license: Optional[str] = None,
    sheet_name: Any = 0,
    **options: Any,
) -> Any:
    """Read caller-supplied option-factor inputs with explicit construction metadata.

    The adapter intentionally does not construct an implied-volatility surface,
    select contracts, or estimate realized variance. Those methodological
    choices are required metadata so different source conventions are not
    silently combined.
    """
    kind = factor_kind.strip().lower()
    if kind not in _OPTION_FACTOR_KINDS:
        allowed = ", ".join(sorted(_OPTION_FACTOR_KINDS))
        raise ValueError(f"unsupported option factor_kind {factor_kind!r}; choose one of: {allowed}")
    if not revision.strip():
        raise ValueError("revision must be a non-empty string")
    if not frequency.strip():
        raise ValueError("frequency must be a non-empty string")
    if not maturity_rule.strip():
        raise ValueError("maturity_rule must be a non-empty string")
    if kind != "option_returns" and not (surface_convention or "").strip():
        raise ValueError("surface_convention is required for implied-moment factor inputs")
    if kind == "variance_risk_premium" and not (realized_variance_method or "").strip():
        raise ValueError("realized_variance_method is required for variance_risk_premium")

    default_source = (
        "Bollerslev–Tauchen–Zhou variance risk premium data"
        if kind == "variance_risk_premium"
        else "Caller-supplied option-factor data"
    )
    default_source_url = (
        "https://doi.org/10.1093/rfs/hhp008"
        if kind == "variance_risk_premium"
        else "caller-specified"
    )
    table = read_factor_dataset(
        path,
        sheet_name=sheet_name,
        source=source or default_source,
        as_of=as_of,
        **options,
    )
    metadata = table.attrs["finkit_factor_dataset"]
    metadata.update(
        {
            "dataset_kind": "option_factor_inputs",
            "factor_kind": kind,
            "revision": revision.strip(),
            "frequency": frequency.strip().lower(),
            "maturity_rule": maturity_rule.strip(),
            "surface_convention": (surface_convention or "not applicable").strip(),
            "realized_variance_method": (
                realized_variance_method.strip()
                if realized_variance_method
                else "not applicable"
            ),
            "underlying_universe": underlying_universe,
            "source_units": source_units or "source units; not rescaled",
            "data_license": data_license or "Caller supplies the file; verify source terms",
            "source_url": default_source_url if source is None else "caller-specified",
            "values_rescaled": False,
        }
    )
    return table


def load_goyal_welch_predictors(
    path: Union[str, Path],
    *,
    vintage: str = "original-2008",
    frequency: str = "monthly",
    as_of: Optional[str] = None,
    data_license: Optional[str] = None,
    sheet_name: Any = 0,
    **options: Any,
) -> Any:
    """Read a caller-downloaded Welch–Goyal equity-premium predictor table.

    The original Welch–Goyal study uses a fixed set of 14 monthly predictors;
    the authors' subsequently updated workbook may contain additional series.
    This adapter preserves the input columns and units and never treats these
    market-level time-series predictors as cross-sectional stock factors.
    """
    if not vintage.strip():
        raise ValueError("vintage must be a non-empty string")
    if not frequency.strip():
        raise ValueError("frequency must be a non-empty string")
    table = read_factor_dataset(
        path,
        sheet_name=sheet_name,
        source="Welch–Goyal equity-premium predictor data",
        as_of=as_of,
        **options,
    )
    table.attrs["finkit_factor_dataset"].update(
        {
            "dataset_kind": "market_premium_time_series_predictors",
            "frequency": frequency.strip().lower(),
            "vintage": vintage.strip(),
            "data_license": data_license or "Check current author/source terms",
            "source_url": "https://sites.google.com/view/agoyal145",
            "original_2008_monthly_predictor_count": 14,
            "values_rescaled": False,
        }
    )
    return table


def load_dgtw_dataset(
    path: Union[str, Path],
    *,
    dataset_kind: str = "benchmark_returns",
    revision: Optional[str] = None,
    as_of: Optional[str] = None,
    data_license: Optional[str] = None,
    **options: Any,
) -> Any:
    """Read a caller-downloaded Daniel–Grinblatt–Titman–Wermers table.

    The official benchmark distribution includes returns, stock assignments,
    and breakpoints. Its source page requires a lawful CRSP/Compustat merged
    database subscription and attribution; Finkit cannot determine whether a
    caller's local file satisfies those conditions.
    """
    allowed_kinds = {"benchmark_returns", "stock_assignments", "breakpoints", "cell_counts"}
    if dataset_kind not in allowed_kinds:
        allowed = ", ".join(sorted(allowed_kinds))
        raise ValueError(f"unsupported DGTW dataset_kind {dataset_kind!r}; choose one of: {allowed}")
    table = read_factor_dataset(
        path,
        source="Daniel–Grinblatt–Titman–Wermers characteristic benchmarks",
        as_of=as_of,
        **options,
    )
    metadata = table.attrs["finkit_factor_dataset"]
    metadata.update(
        {
            "dataset_kind": dataset_kind,
            "data_license": data_license
            or "Requires lawful CRSP/Compustat subscription; verify source conditions",
            "source_terms": "attribution required; verify lawful CRSP/Compustat entitlement",
            "source_url": "https://terpconnect.umd.edu/~wermers/ftpsite/Dgtw/coverpage.htm",
            "source_scope": "US stocks, annual June reconstitution, published sample 1975–2012",
        }
    )
    if revision is not None:
        metadata["revision"] = revision
    return table


def load_jkp_dataset(
    path: Union[str, Path],
    *,
    dataset_kind: str = "factor_returns",
    revision: Optional[str] = None,
    as_of: Optional[str] = None,
    data_license: Optional[str] = None,
    sheet_name: Any = 0,
    **options: Any,
) -> Any:
    """Read one caller-downloaded Jensen–Kelly–Pedersen data table.

    The adapter reads local files only; it never downloads or bundles JKP data.
    Public JKP-distributed factor/portfolio tables are CC BY-NC 4.0. Stock-level
    and firm-characteristic outputs generated from WRDS remain subject to the
    caller's WRDS and vendor terms, so those kinds are marked separately.
    """
    public_kinds = {"factor_returns", "portfolio_returns", "industry_returns", "reference"}
    wrds_kinds = {"stock_returns", "firm_characteristics"}
    if dataset_kind not in public_kinds | wrds_kinds:
        allowed = ", ".join(sorted(public_kinds | wrds_kinds))
        raise ValueError(f"unsupported JKP dataset_kind {dataset_kind!r}; choose one of: {allowed}")

    is_public = dataset_kind in public_kinds
    resolved_license = data_license or (
        "CC BY-NC 4.0" if is_public else "WRDS/vendor terms; verify the source license"
    )
    table = read_factor_dataset(
        path,
        sheet_name=sheet_name,
        source="Jensen–Kelly–Pedersen Global Factor Data",
        as_of=as_of,
        **options,
    )
    metadata = table.attrs["finkit_factor_dataset"]
    metadata.update(
        {
            "dataset_kind": dataset_kind,
            "data_license": resolved_license,
            "commercial_use": False if resolved_license == "CC BY-NC 4.0" else None,
        }
    )
    if revision is not None:
        metadata["revision"] = revision
    return table


def load_hxz_factor_data(
    path: Union[str, Path],
    *,
    model: str = "q",
    frequency: str = "monthly",
    revision: Optional[str] = None,
    as_of: Optional[str] = None,
    data_license: Optional[str] = None,
    **options: Any,
) -> Any:
    """Read caller-downloaded Hou–Xue–Zhang Global-q factor-return data.

    The upstream factors files are CSV with returns in percent. This adapter
    preserves source values and records the q/q5 model and requested frequency;
    it neither downloads data nor rebuilds the factors from CRSP/Compustat.
    """
    model_key = model.strip().lower()
    if model_key not in {"q", "q5"}:
        raise ValueError("model must be 'q' or 'q5'")
    if not frequency.strip():
        raise ValueError("frequency must be a non-empty string")

    table = read_factor_dataset(
        path,
        source="Hou–Xue–Zhang Global-q factor data",
        as_of=as_of,
        **options,
    )
    metadata = table.attrs["finkit_factor_dataset"]
    metadata.update(
        {
            "data_kind": "factor_returns",
            "factor_model": model_key,
            "frequency": frequency.strip().lower(),
            "source_units": "percent",
            "values_rescaled": False,
            "data_license": data_license or "Check current Global-q source terms",
            "source_url": "https://global-q.org/",
            "technical_document_url": "https://global-q.org/uploads/1/2/2/6/122679606/factorstd_2025feb.pdf",
            "upstream_reported_data_through": "2024-12",
        }
    )
    if revision is not None:
        metadata["revision"] = revision
    return table


_CHINA_GLOBAL_Q_CATEGORIES = {
    "momentum": 45,
    "value_versus_growth": 68,
    "investment": 36,
    "profitability": 94,
    "intangibles": 83,
    "frictions": 143,
}


def load_china_global_q_dataset(
    path_or_paths: Union[str, Path, Mapping[str, Union[str, Path]]],
    *,
    category: Optional[str] = None,
    anomaly: Optional[str] = None,
    as_of: Optional[str] = None,
    sheet_name: Any = 0,
    **read_options: Any,
) -> dict[str, Any]:
    """Read caller-downloaded China Global-q quintile portfolio workbooks.

    ``path_or_paths`` may be one category ZIP/Excel file (with ``category``)
    or a mapping from category names to local files. ZIP archives are expected
    to contain the source's per-anomaly ``.xlsx``/``.xls`` workbooks. Returned
    keys use ``category/anomaly_filename`` so names stay unique across the six
    families. Passing ``anomaly`` loads only one matching basename or qualified
    key; without it, all workbooks in the supplied archives are read.

    This is a reader for the authors' published, one-way quintile portfolio
    returns. It does not reconstruct the 469 signal formulas or portfolios
    from raw A-share data, download files, rescale source values, or bundle the
    data. The source page asks users to cite the paper; verify its current
    terms before redistribution or commercial use.
    """
    def normalize_category(value: str) -> str:
        normalized = value.strip().lower().replace("-", "_")
        return "value_versus_growth" if normalized == "value_growth" else normalized

    if isinstance(path_or_paths, Mapping):
        if category is not None:
            raise ValueError("category cannot be provided when path_or_paths is a mapping")
        sources = {
            normalize_category(str(key)): Path(value)
            for key, value in path_or_paths.items()
        }
        if len(sources) != len(path_or_paths):
            raise ValueError("category mapping contains duplicate normalized names")
    else:
        if category is None:
            raise ValueError("category is required when reading one Global-q file")
        category_key = normalize_category(category)
        sources = {category_key: Path(path_or_paths)}

    unknown_categories = sorted(set(sources) - set(_CHINA_GLOBAL_Q_CATEGORIES))
    if unknown_categories:
        allowed = ", ".join(sorted(_CHINA_GLOBAL_Q_CATEGORIES))
        raise ValueError(
            f"unsupported China Global-q category {unknown_categories[0]!r}; "
            f"choose one of: {allowed}"
        )
    if not sources:
        raise ValueError("provide at least one China Global-q category file")
    if not isinstance(sheet_name, (str, int)):
        raise ValueError("sheet_name must select one worksheet for each anomaly file")

    try:
        pandas = import_module("pandas")
    except ImportError as exc:
        raise ImportError(
            "reading China Global-q Excel files requires pandas and an Excel "
            "engine; install `qx-finkit[pandas]`."
        ) from exc

    source_url = "https://www.gsm.pku.edu.cn/finvc/info/1028/1145.htm"
    requested = anomaly.strip().lower() if anomaly is not None else None
    tables: dict[str, Any] = {}
    matches: list[tuple[str, Any]] = []

    def read_workbook(category_key: str, member_name: str, payload: Any) -> None:
        anomaly_id = Path(member_name).stem
        key = f"{category_key}/{anomaly_id}"
        if requested is not None and requested not in {
            anomaly_id.lower(),
            key.lower(),
        }:
            return
        table = pandas.read_excel(
            payload,
            sheet_name=sheet_name,
            **read_options,
        )
        metadata = dict(getattr(table, "attrs", {}).get("finkit_factor_dataset", {}))
        metadata.update(
            {
                "source": "China Global-q anomaly portfolios",
                "source_url": source_url,
                "data_kind": "published_anomaly_portfolio_returns",
                "category": category_key,
                "category_anomaly_count": _CHINA_GLOBAL_Q_CATEGORIES[category_key],
                "anomaly_id": anomaly_id,
                "frequency": "monthly",
                "portfolio_sort": "one-way quintile (1×5)",
                "weighting": "Mainboard value-weighted",
                "market": "Chinese A-shares",
                "data_through": as_of or "2023-12",
                "units": "source units; not rescaled",
                "data_license": "Check current Global-q terms; attribution to the authors' paper is requested",
                "redistribution": "not bundled by Finkit",
            }
        )
        table.attrs["finkit_factor_dataset"] = metadata
        matches.append((key, table))

    for category_key, file_path in sorted(sources.items()):
        suffix = file_path.suffix.lower()
        if suffix == ".zip":
            with ZipFile(file_path) as archive:
                members = sorted(
                    name
                    for name in archive.namelist()
                    if Path(name).suffix.lower() in {".xlsx", ".xls"}
                    and not name.startswith("__MACOSX/")
                )
                if not members:
                    raise ValueError(
                        f"China Global-q archive {file_path} contains no Excel workbooks"
                    )
                for member_name in members:
                    with archive.open(member_name) as workbook:
                        read_workbook(category_key, member_name, BytesIO(workbook.read()))
        elif suffix in {".xlsx", ".xls"}:
            read_workbook(category_key, file_path.name, file_path)
        else:
            raise ValueError(
                f"unsupported China Global-q file format {suffix!r}; "
                "use a category ZIP or an Excel workbook"
            )

    if requested is not None:
        if not matches:
            raise KeyError(f"China Global-q anomaly {anomaly!r} was not found in the supplied files")
        if len(matches) > 1 and "/" not in requested:
            raise ValueError(
                f"China Global-q anomaly basename {anomaly!r} is ambiguous; use category/anomaly"
            )
    tables.update(matches)
    return tables


def load_pastor_stambaugh_dataset(
    path: Union[str, Path], *, as_of: Optional[str] = None
) -> Any:
    """Read the authors' monthly Pástor–Stambaugh liquidity-factor file.

    The official text file stores its column names in percent-prefixed comment
    lines, followed by YYYYMM, aggregate liquidity, the non-traded innovation
    factor, and the traded LIQ_V portfolio factor. The upstream -99 sentinel in
    the traded series marks unavailable early observations and is converted to
    NaN. The file and its license terms are not downloaded or bundled.
    """
    source = "Pástor–Stambaugh liquidity factor data (authors' data library)"
    names = ["month", "liquidity_level", "liq_ps", "liq_ps_traded"]
    table = read_factor_dataset(
        path,
        source=source,
        as_of=as_of,
        comment="%",
        sep=r"\s+",
        header=None,
        names=names,
    )
    pandas = import_module("pandas")
    if table.empty or list(table.columns) != names:
        raise ValueError("Pástor–Stambaugh file must contain four monthly columns")

    month_text = table["month"].astype(str)
    if not month_text.str.fullmatch(r"\d{6}").all():
        raise ValueError("Pástor–Stambaugh month values must use YYYYMM format")
    table["month"] = pandas.to_datetime(month_text, format="%Y%m", errors="raise")
    for column in names[1:]:
        table[column] = pandas.to_numeric(table[column], errors="raise")
    if table["month"].duplicated().any() or not table["month"].is_monotonic_increasing:
        raise ValueError("Pástor–Stambaugh months must be unique and ordered")
    table["liq_ps_traded"] = table["liq_ps_traded"].mask(table["liq_ps_traded"] == -99)

    metadata = table.attrs["finkit_factor_dataset"]
    metadata.update(
        {
            "source_url": "https://faculty.chicagobooth.edu/-/media/faculty/lubos-pastor/data/liq_data_1962_2025.txt",
            "data_page_url": "https://faculty.chicagobooth.edu/lubos-pastor/data",
            "data_through": "2025-12",
            "data_license": "See upstream authors' data page",
            "frequency": "monthly",
            "units": "source units; values are not rescaled",
            "column_semantics": {
                "liquidity_level": "aggregate liquidity level",
                "liq_ps": "non-traded aggregate-liquidity innovation (equation 8)",
                "liq_ps_traded": "traded LIQ_V 10-1 portfolio return",
            },
            "missing_sentinel": {"liq_ps_traded": -99},
        }
    )
    return table
