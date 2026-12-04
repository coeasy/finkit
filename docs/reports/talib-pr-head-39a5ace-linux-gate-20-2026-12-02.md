# TA-Lib Linux strict gate: PR head 39a5ace1

Date: 2026-12-02

Commit: `39a5ace14d6520807155111cb1db6415d70cd7f8`

Workflow: [run 46861730400](https://github.com/coeasy/finkit/actions/runs/46861730400)

Artifact: `15598291039` (`talib-installed-wheel-release-gate`, SHA-256 `8234347e8f59f08a736221e98aac24830e3898f1a0d2170b78d15a1509b4f083`)

## Result

The installed Linux wheel passed API and numeric parity. The 20-round strict speed gate failed because every case median must be strictly faster than TA-Lib.

| Group | Cases | Paired observations | Slow medians | Median-geomean speedup |
|---|---:|---:|---:|---:|
| TA-Lib public overlap | 603 | 12,060 | 210 | 1.354377x |
| Core indicators and representative formulas | 160 | 3,200 | 55 | 1.206039x |

Slow public cases by input size: 84/201 at 1K, 60/201 at 100K, and 66/201 at 1M. Slow core/formula cases: 17/40 at 1K, 11/40 at 10K, 15/40 at 100K, and 12/40 at 1M. API errors: 0; parity failures: 0.

Environment: Linux x86_64 (`Linux-6.8.0-1073-azure`), Python 3.12.16, NumPy 2.3.3, TA-Lib Python/C 0.8.1, Finkit 0.7.0 candidate.

## Slowest public API medians

Ratios are TA-Lib latency divided by Finkit latency; values below 1.0 mean Finkit is slower.

| API | Rows | Median speedup |
|---|---:|---:|
| RVI | 1K | 0.543884x |
| RVI | 100K | 0.548912x |
| SUPERTREND | 1K | 0.561976x |
| SUPERTREND | 100K | 0.589073x |
| RVI | 1M | 0.593985x |
| CDLENGULFING | 1M | 0.594213x |
| SUPERTREND | 1M | 0.595761x |
| PERCENTRANK | 1M | 0.606486x |
| PERCENTRANK | 100K | 0.617228x |
| CDLENGULFING | 1K | 0.617295x |
| PERCENTRANK | 1K | 0.619204x |
| CDLENGULFING | 100K | 0.622632x |
| HA | 1M | 0.659866x |
| CDLEVENINGSTAR | 1M | 0.664009x |
| CDLMATCHINGLOW | 100K | 0.668585x |

## Slowest core/formula medians

| Case | Rows | Median speedup |
|---|---:|---:|
| ATR14 formula | 1K | 0.690759x |
| ATR14 indicator | 1K | 0.774731x |
| ATR14 formula | 10K | 0.785033x |
| KAMA20 formula | 1K | 0.792730x |
| ATR14 indicator | 10K | 0.799899x |
| STD20 formula | 1K | 0.806404x |
| KAMA20 indicator | 1K | 0.829529x |
| OBV indicator | 1K | 0.842642x |
| KAMA20 formula | 100K | 0.844341x |
| KAMA20 indicator | 100K | 0.846523x |

## RVI specialization interpretation

This head restricts the default `(14, 10)` specialization to inputs of at least one million rows. RVI remained slower than TA-Lib at all measured sizes. Its medians differ substantially from the preceding Linux run at head `87d7200e` (0.655684x / 0.675837x / 0.657266x versus 0.543884x / 0.548912x / 0.593985x). The 1M computation path is unchanged between those commits, so the cross-run difference cannot be attributed to the threshold change alone; treat it as run-to-run/environment variation until a same-host paired measurement resolves it.

The run regressed in aggregate relative to the prior 20-round Linux gate at `87d7200e` (179 to 210 slow public medians; 41 to 55 slow core/formula medians). No release is authorized by this result; the strict Linux gate remains a blocker for v0.7.0.
