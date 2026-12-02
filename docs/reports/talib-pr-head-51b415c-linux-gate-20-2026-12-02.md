# TA-Lib Linux strict gate: PR head 51b415c6

Date: 2026-12-02

Commit: `51b415c6260461ab256137b54eb1b1cf357b85fd`

Workflow: [run 46838211627](https://github.com/coeasy/finkit/actions/runs/46838211627)

Artifact: `15586577152` (`talib-installed-wheel-release-gate`, SHA-256 `06b702b814dbc813bba17f181903bb37a1d34bdfbd5652c885bc39b4500dcaa3`)

## Result

The installed Linux wheel passed correctness and numeric parity. The 20-round, per-case speed gate failed because every median must be strictly faster than TA-Lib.

| Group | Cases | Paired observations | Slow medians | Median-geomean speedup |
|---|---:|---:|---:|---:|
| TA-Lib public overlap | 603 | 12,060 | 149 | 1.511486x |
| Core indicators and representative formulas | 160 | 3,200 | 30 | 1.322209x |

Environment: Linux x86_64 (`Linux-6.8.0-1073-azure`), Python 3.12.16, NumPy 2.3.3, TA-Lib Python/C 0.8.1, Finkit 0.7.0 candidate. API errors: 0; numeric parity failures: 0.

## Slowest public API medians

Ratios are TA-Lib latency divided by Finkit latency; values below 1.0 mean Finkit is slower.

| API | Rows | Median speedup |
|---|---:|---:|
| HA | 1M | 0.465x |
| CVI | 1K | 0.569x |
| RVI | 1M | 0.605x |
| SUPERTREND | 1K | 0.606x |
| RVI | 1K | 0.675x |
| ERI | 1M | 0.687x |
| SMI | 1M | 0.689x |
| SUPERTREND | 100K | 0.694x |
| SUPERTREND | 1M | 0.696x |
| RVI | 100K | 0.702x |
| MACDFIX | 1M | 0.702x |
| KC | 1K | 0.711x |
| VORTEX | 1M | 0.761x |
| KDJ | 1K | 0.768x |
| CDLTRISTAR | 1M | 0.774x |

## Slowest core/formula medians

| Case | Rows | Median speedup |
|---|---:|---:|
| ATR14 formula | 1K | 0.799x |
| KAMA20 formula | 1K | 0.803x |
| KAMA20 indicator | 1K | 0.844x |
| ATR14 formula | 1M | 0.853x |
| ATR14 indicator | 1K | 0.887x |
| SAR indicator | 1K | 0.890x |
| TEMA20 indicator | 1K | 0.890x |
| SAR indicator | 100K | 0.906x |
| SAR indicator | 1M | 0.909x |
| STD20 formula | 1K | 0.925x |

The downloaded artifact contains per-round JSON and markdown reports for both groups. The RVI finite-input optimization measured after this run was not included in this wheel; see the [local RVI specialization report](talib-rvi-default-specialization-2026-12-02.md). That Windows-only result requires a fresh Linux validation.

No v0.7.0 tag or release was created.
