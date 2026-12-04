# SIMD finite-scan paired benchmark (2026-12-01)

## Scope

Compared the baseline release wheel with the wheel containing SIMD first-non-finite scans in MACD and KAMA. The paired runner alternated baseline/candidate order for 20 rounds at 1K, 100K and 1M rows. Each run compared the same indicator or compiled formula against TA-Lib and checked output parity.

## Results

No API errors or parity failures occurred across 20 rounds. Candidate-to-baseline median latency:

| Case | Rows | Baseline (µs) | Candidate (µs) | Change | Faster rounds |
|---|---:|---:|---:|---:|---:|
| KAMA20 formula | 1K | 2.170 | 2.163 | -0.1% | 11/20 |
| KAMA20 formula | 100K | 158.702 | 158.582 | -0.2% | 12/20 |
| KAMA20 formula | 1M | 1638.146 | 1627.047 | -0.7% | 10/20 |
| KAMA20 indicator | 1K | 2.313 | 2.293 | -0.9% | 13/20 |
| KAMA20 indicator | 100K | 162.342 | 160.928 | -0.9% | 14/20 |
| KAMA20 indicator | 1M | 1724.856 | 1731.957 | +0.4% | 6/20 |
| MACD indicator | 1K | 3.216 | 3.010 | -6.2% | 20/20 |
| MACD indicator | 100K | 369.531 | 354.654 | -3.8% | 18/20 |
| MACD indicator | 1M | 3131.589 | 3034.265 | -3.1% | 13/20 |

The MACD scan change is retained: it has consistent median improvement at all sizes and won every 1K round. KAMA is retained with it because two sizes improved and its lone regression was under 1%; the KAMA effect is small and noisy, so it is not counted as a confirmed optimization.

This does not satisfy the strict TA-Lib speed requirement. The candidate remains slower for all measured KAMA cases and all three MACD cases. The paired report is in [summary.json](talib-finite-scan-simd-paired-20-2026-12-01/summary.json); each baseline/candidate round is retained in that directory.

## Next work

Continue from the complete 20-round inventory. Prioritize Heikin-Ashi at 1M, SuperTrend at all sizes, ERI at 1M, RVI at all sizes, Coppock at 1K/100K/1M, and the remaining formula/core cases. For each proposed kernel change, require paired multi-round timing and parity before retaining it. Re-run both the core and full-overlap gates before any v0.7.0 release.
