"""A single inventory of the factor-related APIs shipped by Finkit.

The entries are derived from the native registries at runtime so the catalog
cannot advertise a factor library or model that the installed build cannot
load. Catalog responses expose metadata, not formula bodies or dataset rows.
"""

from __future__ import annotations

from . import finkit as _native
from .factor_data import _AQR_DATASETS


_LIBRARY_REFERENCES = {
    "alpha158": "https://github.com/microsoft/qlib",
    "amihud": "https://doi.org/10.1111/0022-1082.00424",
    "classic_fundamental": (
        "https://papers.ssrn.com/sol3/papers.cfm?abstract_id=2598; "
        "https://doi.org/10.1016/j.jfineco.2013.01.003; "
        "https://doi.org/10.1111/j.1540-6261.2008.01370.x; "
        "https://doi.org/10.1111/j.1540-6261.2008.01335.x"
    ),
    "classic_liquidity": (
        "https://doi.org/10.1111/j.1540-6261.1984.tb03897.x; "
        "https://doi.org/10.1111/j.1540-6261.2012.01729.x"
    ),
    "classic_momentum": (
        "https://doi.org/10.1111/j.1540-6261.1993.tb04702.x; "
        "https://doi.org/10.1111/0022-1082.00346"
    ),
    "classic_risk": (
        "https://doi.org/10.1111/j.1540-6261.2006.00836.x; "
        "https://doi.org/10.1016/j.jfineco.2010.08.014"
    ),
    "classic_value": "https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library/f-f_factors.html",
    "gtja_alpha191": "https://guorn.com/static/upload/file/3/134065454575605.pdf",
}

_DATA_SOURCES = (
    {
        "id": "dataset/openap",
        "name": "openap",
        "kind": "dataset_connector",
        "availability": "optional_dependency",
        "api": "openap_source",
        "inputs": ["separately installed openassetpricing client"],
        "data_terms": "Upstream OpenAP data terms apply; data is not bundled.",
        "source": "https://www.openassetpricing.com/",
    },
    {
        "id": "dataset/ken_french",
        "name": "ken_french",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_french_factor_data",
        "inputs": ["caller-downloaded CSV or ZIP"],
        "data_terms": "Caller supplies the file and follows its source terms.",
        "source": "https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html",
    },
    {
        "id": "dataset/fixed_income",
        "name": "fixed_income",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_fixed_income_factor_data",
        "inputs": ["caller-downloaded factor table", "factor_family", "vintage", "frequency"],
        "data_terms": "Caller supplies the file and follows the selected source terms.",
        "source": "https://www.newyorkfed.org/research/data_indicators/term-premia-tabs",
        "supported_families": [
            "fama_french_term_default",
            "cochrane_piazzesi",
            "ludvigson_ng",
            "adrian_crump_moench",
        ],
    },
    {
        "id": "dataset/options",
        "name": "options",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_option_factor_data",
        "inputs": [
            "caller-supplied option table",
            "factor_kind",
            "revision",
            "maturity_rule",
            "surface_convention",
            "realized_variance_method",
        ],
        "data_terms": "Caller supplies option data and follows the underlying source terms.",
        "source": "https://doi.org/10.1093/rfs/hhp008",
        "supported_families": [
            "variance_risk_premium",
            "risk_neutral_skew",
            "risk_neutral_kurtosis",
            "option_returns",
        ],
    },
    {
        "id": "dataset/welch_goyal",
        "name": "welch_goyal",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_goyal_welch_predictors",
        "inputs": ["caller-downloaded author workbook or table", "vintage"],
        "data_terms": "Caller supplies the file and follows current author/source terms.",
        "source": "https://sites.google.com/view/agoyal145",
    },
    {
        "id": "dataset/dgtw",
        "name": "dgtw",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_dgtw_dataset",
        "inputs": ["caller-downloaded benchmark table", "dataset_kind"],
        "data_terms": (
            "Requires lawful CRSP/Compustat entitlement and attribution; "
            "caller supplies the file."
        ),
        "source": "https://terpconnect.umd.edu/~wermers/ftpsite/Dgtw/coverpage.htm",
    },
    {
        "id": "dataset/aqr",
        "name": "aqr",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_aqr_factor_data",
        "generic_api": "load_aqr_dataset",
        "inputs": [
            "caller-downloaded workbook or table",
            "dataset_id",
            "vintage",
            "frequency",
            "source_units",
        ],
        "supported_datasets": [
            {
                "id": dataset_id,
                "name": spec["name"],
                "dataset_kind": spec["dataset_kind"],
                "series_status": spec["series_status"],
                "source": spec["source_url"],
                **(
                    {"rights_status": spec["rights_status"]}
                    if "rights_status" in spec
                    else {}
                ),
            }
            for dataset_id, spec in sorted(_AQR_DATASETS.items())
        ],
        "data_terms": "Dataset-specific AQR terms apply; data is not bundled.",
        "source": "https://www.aqr.com/Insights/Datasets",
    },
    {
        "id": "dataset/hxz_global_q",
        "name": "hxz_global_q",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_hxz_factor_data",
        "inputs": ["caller-downloaded CSV", "model=q|q5", "frequency", "revision"],
        "data_terms": "Caller supplies the file and follows current Global-q source terms.",
        "source": "https://global-q.org/",
    },
    {
        "id": "dataset/china_global_q",
        "name": "china_global_q",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_china_global_q_dataset",
        "inputs": ["caller-downloaded category ZIP or workbook", "category", "anomaly"],
        "data_terms": "Published portfolio returns; cite authors and verify source terms.",
        "source": "https://www.gsm.pku.edu.cn/finvc/info/1028/1145.htm",
    },
    {
        "id": "dataset/jensen_kelly_pedersen",
        "name": "jensen_kelly_pedersen",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_jkp_dataset",
        "inputs": ["caller-downloaded table", "dataset_kind", "revision"],
        "data_terms": (
            "Public distributed tables are CC BY-NC 4.0; WRDS/vendor outputs "
            "retain their source terms. Data is not bundled."
        ),
        "source": "https://jkpfactors.com/data",
    },
    {
        "id": "dataset/pastor_stambaugh",
        "name": "pastor_stambaugh",
        "kind": "dataset_connector",
        "availability": "local_file",
        "api": "load_pastor_stambaugh_dataset",
        "inputs": ["caller-downloaded author data file"],
        "data_terms": "Caller supplies the file and follows its source terms.",
        "source": "https://faculty.chicagobooth.edu/lubos-pastor/data",
    },
)


def factor_catalog() -> dict[str, object]:
    """Return the installed factor, feature-set, model, and data-source catalog.

    The result is a fresh JSON-serializable object on every call. ``status``
    describes the installed runtime: formula libraries and feature sets are
    directly callable, while dataset connectors can require optional software
    or caller-supplied files. This catalog does not include formula text or
    dataset rows.
    """

    entries: list[dict[str, object]] = []

    for name in _native.available_feature_sets():
        feature_set = _native.feature_set(name)
        reference = "https://github.com/microsoft/qlib"
        entries.append(
            {
                "id": f"feature_set/{name}",
                "name": name,
                "kind": "feature_set",
                "availability": "callable",
                "api": "feature_set",
                "feature_count": len(feature_set),
                "input_fields": ["open", "high", "low", "close", "vwap", "volume"],
                "output": "time_by_feature_matrix",
                "source": reference,
                "data_terms": "Qlib source license applies; caller supplies market data.",
            }
        )

    for name in _native.available_factor_libraries():
        library = _native.factor_library(name)
        names = library.names()
        inputs: set[str] = set()
        for factor_name in names:
            inputs.update(library.describe(factor_name)["dependencies"])
        entries.append(
            {
                "id": f"factor_library/{name}",
                "name": name,
                "kind": "factor_library",
                "availability": "callable",
                "api": "factor_library",
                "factor_count": len(names),
                "single_series_count": len(library.single_series_names()),
                "panel_only_count": len(library.panel_only_names()),
                "input_fields": sorted(inputs),
                "source": _LIBRARY_REFERENCES.get(name),
                "data_terms": (
                    "Caller supplies the required market fields; see the cited "
                    "source and package notices for reuse conditions."
                ),
                **(
                    {
                        "rights_status": (
                            "Experimental catalog of all 191 source entries. "
                            "Redistribution rights have not been confirmed; "
                            "see the packaged GTJA notice."
                        )
                    }
                    if name == "gtja_alpha191"
                    else {}
                ),
            }
        )

    for model in _native.factor_model_catalog():
        entries.append(
            {
                "id": f"factor_model/{model['id']}",
                "name": model["id"],
                "kind": "factor_model",
                "availability": "callable_with_factor_returns",
                "api": "factor_model",
                "factor_columns": list(model["factors"]),
                "dependent_returns_are_excess": model[
                    "dependent_returns_are_excess"
                ],
                "source": model["source"],
                "data_terms": "Caller supplies aligned factor and asset return series.",
            }
        )

    entries.extend(dict(source) for source in _DATA_SOURCES)
    return {"schema_version": 1, "entries": entries}
