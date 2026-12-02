# Coppock preflight split candidate rejected (2026-12-01)

## Experiment

Split the default Coppock fast-path eligibility scan into the range that can be used as ROC denominators and the unused denominator tail. This removes an index comparison from the hot scan while preserving the original finite, magnitude, and zero-denominator checks. A release abi3 candidate wheel was compared with the baseline wheel in 20 alternating rounds at 1K, 100K and 1M rows.

## Result

| Rows | Baseline median (us) | Candidate median (us) | Change | Candidate faster rounds | Candidate / TA-Lib |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 4.796 | 4.775 | 0.5% faster | 11/20 | 0.661x |
| 100,000 | 423.025 | 413.402 | 1.9% faster | 18/20 | 0.717x |
| 1,000,000 | 4826.847 | 4872.012 | 0.8% slower | 8/20 | 0.659x |

There were zero API errors and zero parity failures. The change was reverted: the gain was limited to 100K, while 1K was within noise and 1M regressed. Coppock remains slower than TA-Lib at every measured size and needs a different kernel-level optimization.

Raw baseline/candidate rounds: [paired benchmark directory](talib-coppock-preflight-paired-20-2026-12-01/).
