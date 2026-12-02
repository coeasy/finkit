# MACD warm-up loop split candidate rejected (2026-12-01)

## Experiment

Split the fused MACD kernel into a signal warm-up block, the first signal output, and a branch-free steady-state loop. The purpose was to remove per-bar checks for the slow EMA start and signal warm-up state. Compared the release candidate against the SIMD-scan baseline for 20 alternating rounds at 1K/10K/100K/1M.

## Result

| Rows | Baseline median (us) | Candidate median (us) | Candidate faster rounds |
|---:|---:|---:|---:|
| 1,000 | 3.000 | 3.006 | 13/20 |
| 10,000 | 16.566 | 16.692 | 6/20 |
| 100,000 | 355.151 | 363.572 | 9/20 |
| 1,000,000 | 3084.722 | 3082.552 | 10/20 |

There were zero API errors and zero parity failures. Wins were inconsistent, and 10K/100K medians regressed. The branch-free split was reverted; the existing fused loop remains.

Raw per-round results: [paired benchmark directory](talib-macd-split-loop-paired-20-2026-12-01/).
