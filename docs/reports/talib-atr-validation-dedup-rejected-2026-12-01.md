# ATR validation deduplication trial rejected (2026-12-01)

## Experiment

The allocating ATR API validated OHLC lengths and minimum input length, then delegated to `atr_into`, which repeated those checks. The candidate moved the shared recurrence into a private validated kernel so each public path validates once. An abi3 release wheel was checked against the prior SIMD-scan wheel in 20 alternating rounds at 1K/10K/100K/1M, for both the ATR indicator and compiled formula paths.

## Result

| Case | Rows | Baseline (us) | Candidate (us) | Change | Faster rounds |
|---|---:|---:|---:|---:|---:|
| Formula | 1K | 1.634 | 1.645 | 0.5% slower | 9/20 |
| Formula | 10K | 10.586 | 10.536 | 0.5% faster | 12/20 |
| Formula | 100K | 102.108 | 101.483 | 0.6% faster | 14/20 |
| Formula | 1M | 1059.727 | 1078.561 | 1.8% slower | 9/20 |
| Indicator | 1K | 1.661 | 1.657 | 0.2% faster | 11/20 |
| Indicator | 10K | 10.538 | 10.537 | no material change | 9/20 |
| Indicator | 100K | 104.448 | 103.488 | 0.5% faster | 12/20 |
| Indicator | 1M | 1147.719 | 1131.415 | 1.4% faster | 11/20 |

There were zero API errors and zero parity failures. Most changes were within 0.5%, winning rounds were inconsistent, and the 1M formula regressed. The refactor was reverted; this is not a confirmed optimization. ATR remains a major slow case.

Raw per-round results: [paired benchmark directory](talib-atr-validation-split-paired-20-2026-12-01/).
