# Heikin-Ashi AVX2 input-guard trial

Date: 2026-12-01

## Change under evaluation

The candidate removed repeated finite-value comparisons for OHLC vectors, relying on the already-checked finite Heikin-Ashi close sum to reject non-finite input, while retaining signed-zero and derived-value checks.

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.241 us | 2.168 us | 2.3% | 15/20 | 1.004x |
| 100,000 | 713.608 us | 753.539 us | -7.2% | 5/20 | 1.063x |
| 1,000,000 | 8351.251 us | 8047.258 us | 3.3% | 12/20 | 0.591x |

API errors: 0; numeric parity failures: 0. The improvement did not hold across all sizes, and the 100K regression was material. The candidate was reverted; it is not part of the current source.

Raw paired measurements: `talib-heikin-zero-guard-trial-2026-12-01/summary.json`.
