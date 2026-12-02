# Matched-binary core and formula TA-Lib gate

Date: 2026-12-01<br>
Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1.

The generic Python wrapper and current signature-specialized wrapper were
paired on the same Finkit extension binary (SHA-256
`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`). The
focused suite has 32 formula cases and 128 indicator cases across 1K/10K/100K/
1M inputs, measured for 20 alternating paired rounds: 3,200 observations per
side. There were **0 API errors and 0 parity failures**.

| Input length | Candidate slower than TA-Lib | Median paired latency reduction |
|---:|---:|---:|
| 1,000 | 9 / 40 | 5.30% |
| 10,000 | 1 / 40 | 0.90% |
| 100,000 | 1 / 40 | 0.25% |
| 1,000,000 | 0 / 40 | 0.46% |
| All 160 cases | 11 / 160 | — |

The candidate's per-case geometric mean speedup versus TA-Lib is 1.8997×. The
remaining slow cases are:

- **1K:** OBV 0.785×, MIDPOINT14 0.838×, WMA20 0.839×, formula RSI14 0.842×,
  indicator RSI14 0.882×, formula MA20 0.908×, BBANDS20 0.939×, TRANGE 0.982×,
  AD 0.999×.
- **10K:** OBV 0.959×.
- **100K:** OBV 0.997×.
- **1M:** none.

## Decision

The wrapper change reduces paired latency most clearly for short calls, but
the strict core/formula gate still fails: 11/160 medians remain below TA-Lib.
The full public-overlap gate also remains failed at 54/603. Do not release
v0.7.0 until both strict gates and the factor-library correctness and packaging
checks are complete.

Machine-readable paired results:
[`summary.json`](talib-signature-wrapper-release-core-matched-paired-20-2026-12-01/summary.json).
