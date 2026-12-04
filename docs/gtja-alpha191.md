# GTJA Alpha191

Finkit's working tree includes all 191 experimental formulas in the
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
assert len(lib) == 191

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
catalog exposes `names`, `describe`, `expression`, and `dependencies`. All 191
entries are panel-only; one-dimensional `evaluate` is rejected so `RANK` is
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
- Six entries have related definitions in the separately published WorldQuant
  paper. Finkit does not include that formula collection while redistribution
  rights remain unconfirmed; this GTJA catalog remains experimental.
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

A Linux x86_64 Criterion run measured the full 191-entry sweep at 250 dates x
16 symbols (764,000 factor cells): 101.35-111.73 ms per sweep, with estimated
throughput of 6.84-7.54 million factor cells/second. This is a local baseline,
not a cross-platform result or a TA-Lib comparison. Python tests compare the
full matrix for every formula with an independent NumPy expression evaluator.
That reference reads the same reviewed formula manifest, so it validates
operator and execution parity between the Python reference and Rust engine;
it does not establish that the manifest transcription matches the source paper.

The official DolphinDB notes document several source ambiguities: their module
uses percentile-style `RANK`/`TSRANK`, defines `SMA` with smoothing factor
`n/m`, and treats `SUMAC` as `SUM`. The linked `191_data.zip` contains only the
raw `datatest.csv` inputs, not expected Alpha outputs. The NumPy expression
evaluator validates formula execution against the current manifest, but there
is no independent source-paper output dataset. The remaining audit must decide
which manifest differences are transcription repairs and document the chosen
input and operator conventions.

## Rights notice

This is an experimental implementation, and no GTJA redistribution license
has been confirmed. At the maintainer's direction, it is being prepared for the
next release with this provenance and objection-removal notice. The notice does
not grant a license or imply permission. If a rights holder objects, stop
further distribution and remove the formulas, generated code, documentation,
and release artifacts under project control promptly. See
[NOTICE-GTJA-ALPHA191.md](NOTICE-GTJA-ALPHA191.md).
