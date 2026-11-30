"""Optional adapters for public factor datasets.

Finkit does not bundle upstream dataset code or research data. OpenAP is loaded
through its separately installed client; French and AQR files are read from a
local copy selected by the caller.
"""

from __future__ import annotations

from importlib import import_module
from pathlib import Path
from typing import Any, Optional, Sequence, Union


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
