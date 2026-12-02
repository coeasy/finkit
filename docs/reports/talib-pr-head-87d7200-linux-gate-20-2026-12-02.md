# TA-Lib Linux strict gate: PR head 87d7200e

Date: 2026-12-02

Commit: `87d7200ec9572121759d9a886cad49ac68433cac`

Workflow: [run 46852110905](https://github.com/coeasy/finkit/actions/runs/46852110905)

Artifact: `15593063807` (`talib-installed-wheel-release-gate`, SHA-256 `204f70d2cc23b0c0579d2862cb0f9ac21a4c5217d58ecbd4808c643d43fd2cf3`)

## Result

The installed Linux wheel passed correctness and numeric parity. The 20-round, per-case speed gate failed because every median must be strictly faster than TA-Lib.

| Group | Cases | Paired observations | Slow medians | Median-geomean speedup |
|---|---:|---:|---:|---:|
| TA-Lib public overlap | 603 | 12,060 | 179 | 1.476386x |
| Core indicators and representative formulas | 160 | 3,200 | 41 | 1.286357x |

Environment: Linux x86_64 (`Linux-6.8.0-1073-azure`), Python 3.12.16, NumPy 2.3.3, TA-Lib Python/C 0.8.1, Finkit 0.7.0 candidate. API errors: 0; numeric parity failures: 0.

## Slowest public API medians

Ratios are TA-Lib latency divided by Finkit latency; values below 1.0 mean Finkit is slower.

| API | Rows | Median speedup |
|---|---:|---:|
| SUPERTREND | 1K | 0.585x |
| HMA | 1M | 0.607x |
| HMA | 100K | 0.610x |
| HMA | 1K | 0.614x |
| SUPERTREND | 1M | 0.641x |
| SUPERTREND | 100K | 0.643x |
| CDLHARAMICROSS | 1M | 0.652x |
| RVI | 1K | 0.656x |
| RVI | 1M | 0.657x |
| CDLHARAMICROSS | 100K | 0.658x |
| CDLHARAMICROSS | 1K | 0.669x |
| HA | 1M | 0.669x |
| CDLTASUKIGAP | 1M | 0.671x |
| RVI | 100K | 0.676x |
| CDLTASUKIGAP | 1K | 0.692x |

## Slowest core/formula medians

| Case | Rows | Median speedup |
|---|---:|---:|
| STD20 formula | 1K | 0.740x |
| KAMA20 formula | 1K | 0.800x |
| ATR14 formula | 1K | 0.801x |
| STD20 formula | 10K | 0.801x |
| STDDEV20 indicator | 10K | 0.810x |
| STD20 formula | 100K | 0.811x |
| STD20 formula | 1M | 0.812x |
| STDDEV20 indicator | 1M | 0.813x |
| STDDEV20 indicator | 100K | 0.814x |
| OBV indicator | 1K | 0.823x |

The RVI candidate improved the 1M median speed ratio from 0.605x to 0.657x, but remained slower than TA-Lib. It regressed the 1K and 100K ratios from 0.675x/0.702x to 0.656x/0.676x. The next candidate restricts that specialization to the measured 1M-row case and requires a fresh Linux wheel gate.

No v0.7.0 tag or release was created.
