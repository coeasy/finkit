# KC ATR FMA candidate — rejected

Date: 2026-12-01

## Experiment

Changed the fused Keltner ATR recurrence from `atr += (true_range - atr) *
inverse_period` to the algebraically equivalent `atr.mul_add(decay,
true_range * inverse_period)`. The comparison used installed abi3 wheels, 20
alternating paired rounds, and the prior integrated-validation-scan wheel as
baseline on Linux x86_64. All calls checked against TA-Lib 0.8.1.

## Result

| Rows | Baseline median | Candidate median | Latency change | Candidate faster rounds | Candidate / TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 5.958 us | 7.062 us | 18.8% slower | 1/20 | 0.569x |
| 100,000 | 835.851 us | 944.298 us | 12.5% slower | 1/20 | 1.262x |
| 1,000,000 | 9,990.503 us | 10,825.197 us | 6.7% slower | 5/20 | 1.273x |

API errors: 0. TA-Lib parity failures: 0. The candidate was reverted at all
sizes; the existing non-FMA ATR recurrence remains.

Raw paired measurements: [paired benchmark directory](talib-kc-fma-paired-20-2026-12-01/).
