# ATR AVX2 steady-state paired benchmark

## Change

The AVX2+FMA path now computes four independent True Range values together, then applies the Wilder ATR recurrence in original row order with FMA. NaN and zero-range lanes use the scalar True Range path to preserve edge behavior. CPUs with FMA but without AVX2 retain the scalar FMA recurrence; other CPUs retain the existing scalar recurrence.

## Validation

- Rust release test `atr_fma_path_matches_scalar_reference_with_nan_and_tail`: **1 passed**.
- Paired baseline/candidate benchmark: `release-core`, ATR14 indicator and formula paths, 1K/100K/1M rows, 20 alternating rounds.
- API errors: **0**. TA-Lib parity failures: **0**.

| Path | Rows | Baseline median (µs) | Candidate median (µs) | Latency reduction | Candidate faster rounds | Speedup vs TA-Lib |
|---|---:|---:|---:|---:|---:|---:|
| Formula | 1,000 | 1.777 | 1.656 | 6.5% | 19/20 | 3.522× |
| Formula | 100,000 | 95.815 | 86.155 | 9.6% | 17/20 | 6.504× |
| Formula | 1,000,000 | 1,871.038 | 1,579.267 | 14.5% | 16/20 | 3.837× |
| Indicator | 1,000 | 1.887 | 1.784 | 5.5% | 18/20 | 3.359× |
| Indicator | 100,000 | 97.992 | 87.621 | 9.5% | 20/20 | 5.359× |
| Indicator | 1,000,000 | 1,681.813 | 1,517.388 | 8.8% | 17/20 | 3.976× |

## Decision and scope

**Accepted.** Median latency improved at every measured size and path, with 16–20 of 20 rounds faster than the pre-change binary. The dedicated benchmark is not a full release gate: the all-API TA-Lib 20-round suite and formula/core suite still need to be rerun on the release candidate. This result alone does not change release readiness.

Machine-readable per-round results and summary are in this directory: [`summary.json`](talib-atr-avx2-trial-paired-20-2026-12-01/summary.json).
