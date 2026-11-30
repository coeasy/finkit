# GTJA Alpha191

Finkit's working tree includes 185 currently available formulas in the
`factor_library("gtja_alpha191")` panel catalog, drawn from the 191 numbered
entries in Table 6 and Appendix 2 of
Guotai Junan Securities Research's 2017 report *A Multi-Factor Stock Selection
System Based on Short-Term Price-Volume Characteristics*. See the
[source report](https://guorn.com/static/upload/file/3/134065454575605.pdf)
and DolphinDB's [input and operator notes](https://docs.dolphindb.cn/zh/modules/gtja191Alpha/191alpha.html).

## Python API

GTJA formulas mix rolling time-series operations with cross-sectional ranking,
so evaluate them over aligned `(time, symbols)` matrices:

```python
lib = finkit.factor_library("gtja_alpha191")
assert len(lib) == 185

values = lib.evaluate_panel(
    "Alpha1",
    timestamps,
    symbols,
    {
        "open": open_panel,
        "high": high_panel,
        "low": low_panel,
        "close": close_panel,
        "volume": volume_panel,
        "vwap": vwap_panel,
    },
)
all_values = lib.evaluate_panel_all(timestamps, symbols, fields)
```

Each matrix must be C-contiguous `float64` with shape `(time, symbols)`. The
catalog exposes `names`, `describe`, `expression`, and `dependencies`. All 185
available entries are panel-only; one-dimensional `evaluate` is rejected so `RANK` is
never silently treated as a time-series rank.

## Inputs

The common fields are `open`, `high`, `low`, `close`, `volume`, and `vwap`.
`RET` is derived from close when not supplied. Other formulas may need
`amount`, `index_open`, `index_close`, `mkt`, `smb`, or `hml`. When no `amount`
field is supplied, the panel resolver derives it from `vwap * volume` (or
`close * volume`); when `vwap` is absent but amount is present, it derives
`amount / volume`. Supply the vendor's own VWAP and traded amount when exact
market-data parity matters.

The panel resolver derives the report's `HD`, `LD`, `TR`, `DTM`, `DBM`, and
`SEQUENCE` helpers. Input aliases `BANCHMARKINDEXCLOSE` / `BANCHMARKINDEXOPEN`
are normalized to `index_close` / `index_open` for the report's misspelling.

## Semantics and known ambiguities

- `RANK(x)` is percentile rank across symbols for each date; `TSRANK(x, n)` is
  the current point's percentile rank within that symbol's trailing window.
- `SMA(x, n, m)` uses the report's recursive smoothing formula. Rolling
  operators require a complete window. Missing values are not filled.
- `REGBETA` uses rolling OLS with an intercept. `REGRESI` returns the latest
  observation's residual from rolling OLS. Singular windows return NaN.
- Alpha143 uses its report-defined recursive `SELF` variable, initialized at
  1.0. Alpha30 needs the caller's `mkt`, `smb`, and `hml` series; Alpha75,
  Alpha149, Alpha181, and Alpha182 need benchmark fields.
- The source report's scan has several malformed or underspecified formula
  cells. The checked-in manifest normalizes clear spelling errors and records
  deliberate repairs for Alpha28, Alpha30, Alpha36, Alpha143, Alpha165,
  Alpha166, and Alpha183. These entries require parity review against an
  authorized reference before being described as bit-for-bit compatible.
- Six source entries are withheld from the public catalog because their
  expressions exactly overlap a separate formula collection whose
  redistribution rights are unconfirmed. Their expressions are absent from
  source, generated artifacts, tests, and release packages.
- A source-text audit against the public DolphinDB module found all 191 formula
  numbers, with 155 normalized comment expressions matching the manifest and
  36 text differences. This is not a numerical parity check; the differences
  and remaining release work are tracked in the
  [GTJA source audit](reports/gtja-alpha191-source-audit-2026-11-28.md).
- The research report does not define data-vendor adjustments, missing-bar
  policy, or all tie / standard-deviation details. Results can differ across
  providers and reference ports even when formula labels match.

## Performance contract

Formula tables are parsed once when the catalog is first built. The rolling
single-predictor `REGBETA` path updates sufficient statistics in O(time ×
symbols); panel-derived inputs are cached for reuse. This is an execution
optimization, not evidence that the composite formulas beat TA-Lib.
Alpha191 formulas do not have a one-to-one TA-Lib equivalent. Compare shared
primitives individually against TA-Lib and compare full library sweeps using
latency, throughput, and memory at fixed panel shapes. Do not claim a TA-Lib
speed advantage until those measurements exist.

The historical Rust sweep on a Windows x86_64 host, 250 dates × 16 symbols,
measured all 191 source entries before the rights holdback: 122.49–135.55 ms,
with a 128.22 ms median. It is not a benchmark of the current 185-entry public
catalog. Refresh the timing after catalog changes and independent numerical
references are finalized; no per-factor reference golden has yet established
full numerical parity.

The official DolphinDB notes document several source ambiguities: their module
uses percentile-style `RANK`/`TSRANK`, defines `SMA` with smoothing factor
`n/m`, and treats `SUMAC` as `SUM`. The linked `191_data.zip` contains only the
raw `datatest.csv` inputs, not expected Alpha outputs. Those notes help fix
operator conventions but do not provide independent per-formula goldens; the
remaining audit must compare each formula against an independently generated
reference and record any transcription or convention differences.

## Rights notice

This is an experimental implementation, and no GTJA redistribution license
has been confirmed. At the maintainer's direction, it is being prepared for the
next release with this provenance and objection-removal notice. The notice does
not grant a license or imply permission. If a rights holder objects, stop
further distribution and remove the formulas, generated code, documentation,
and release artifacts under project control promptly. See
[NOTICE-GTJA-ALPHA191.md](NOTICE-GTJA-ALPHA191.md).
