# TA-Lib Linux strict gate: PR head 4580d56d

Date: 2026-12-02\
Commit: `4580d56d2b9abad45994bf440bfe0be0da16195b`\
Workflow: [run 46825892647](https://github.com/coeasy/finkit/actions/runs/46825892647)\
Artifact: `15581146075` (`talib-installed-wheel-release-gate`, SHA-256 `cad1ecb890ecb821176061dfd25a313bcd1e3c62e3823cf128913b876e235b0f`)

## Result

The installed Linux wheel passed the correctness and parity checks. The 20-round strict per-case speed gate failed: every median must be strictly faster than TA-Lib.

| Group | Cases | Paired observations | Slow medians | Median-geomean speedup |
|---|---:|---:|---:|---:|
| TA-Lib public overlap | 603 | 12,060 | 202 | 1.394609x |
| Core indicators and representative formulas | 160 | 3,200 | 58 | 1.196601x |

Environment: Linux x86_64, Python 3.12.16, NumPy 2.3.3, TA-Lib Python/C 0.8.1, Finkit 0.7.0 candidate. API errors: 0; numeric parity failures: 0.

## Slowest public API medians

The ratios below are TA-Lib latency divided by Finkit latency; values below 1.0 mean Finkit is slower.

| API | Rows | Median speedup |
|---|---:|---:|
| RVI | 1K | 0.52x |
| RVI | 100K | 0.52x |
| RVI | 1M | 0.52x |
| SUPERTREND | 1K | 0.55x |
| SUPERTREND | 100K | 0.58x |
| SUPERTREND | 1M | 0.59x |
| PERCENTRANK | 1M | 0.61x |
| PERCENTRANK | 100K | 0.62x |
| PERCENTRANK | 1K | 0.62x |
| HA | 1M | 0.63x |

The next recurring cases include `CDLTRISTAR`, `TRIX`, `RMA`, `CVI`, `CMOU`, `WCLPRICE`, `T3`, and candle-pattern routines.

## Slowest core/formula medians

| Case | Rows | Median speedup |
|---|---:|---:|
| ATR14 formula | 1K | 0.689x |
| ATR14 indicator | 1K | 0.759x |
| KAMA20 formula | 1K | 0.783x |
| ATR14 formula | 10K | 0.785x |
| TEMA20 indicator | 1K | 0.803x |
| STD20 formula | 1K | 0.803x |
| OBV indicator | 10K | 0.822x |
| KAMA20 indicator | 1K | 0.824x |

The artifact contains the 20 round reports and per-case medians for both groups. This report is the completed result for `4580d56d`; the subsequent RVI long-series optimization was not included in that wheel and needs a fresh Linux run.

No v0.7.0 tag or release was created.
