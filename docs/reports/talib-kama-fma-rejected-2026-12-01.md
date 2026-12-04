# KAMA FMA recurrence candidate rejected (2026-12-01)

## Experiment

Added an FMA-specialized steady-state recurrence to KAMA for CPUs that expose FMA. Compared an installed release wheel against the same SIMD-scan baseline in 20 alternating rounds, covering both the public indicator and compiled formula path at 1K/10K/100K/1M rows.

## Result

| Path | Rows | Candidate latency change vs baseline | Faster rounds | TA-Lib/Finkit speedup |
|---|---:|---:|---:|---:|
| Formula | 1K | 0.1% faster | 10/20 | 0.831x |
| Formula | 10K | no material change | 10/20 | 0.952x |
| Formula | 100K | 0.4% faster | 11/20 | 0.967x |
| Formula | 1M | 1.0% faster | 12/20 | 0.956x |
| Indicator | 1K | no material change | 10/20 | 0.782x |
| Indicator | 10K | 0.6% faster | 14/20 | 0.949x |
| Indicator | 100K | 0.2% faster | 11/20 | 0.968x |
| Indicator | 1M | 1.0% slower | 8/20 | 0.956x |

There were zero API errors and zero parity failures. Most changes are within measurement noise, and the indicator 1M case regressed. The FMA helper was removed. KAMA remains slower than TA-Lib in all measured cases.

Raw paired results: [paired benchmark directory](talib-kama-fma-paired-20-2026-12-01/).
