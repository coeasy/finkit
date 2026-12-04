# MACDFIX AVX2 block trial (rejected, 2026-12-03)

## Candidate

For inputs of at least 262,144 rows, the trial evaluated the two fixed MACD
EMAs and the signal EMA in four-sample AVX2/FMA blocks, producing the signal
directly from each four-value MACD block. Short inputs retained the existing
path. A targeted Rust comparison over 262,147 rows and signal periods 1, 5, 9,
and 27 matched the scalar FMA recurrence within tolerance.

## Measurement

Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib Python/C 0.8.1. Each installed
wheel was measured for 30 alternating rounds at 1K, 100K, and 1M rows. Order was
candidate, baseline, baseline, candidate. All four runs recorded zero API
errors and zero parity failures.

| Rows | Baseline Finkit median (µs) | Candidate median (µs) | Baseline speed vs TA-Lib | Candidate speed vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.29 | 2.21 | 1.075× | 1.074× |
| 100,000 | 331.97 | 316.16 | 1.334× | 1.286× |
| 1,000,000 | 4,708.21 | 4,887.91 | 0.659× | 0.657× |

The only size using the candidate path, 1M rows, showed no improvement: the
candidate median was 3.8% slower than the baseline, and the ratio to TA-Lib was
effectively unchanged. The candidate is rejected and its code was removed.

## Raw runs

- [Baseline, forward order](talib-macdfix-avx2-block-trial-rejected-2026-12-03/baseline-r1.json)
- [Baseline, reverse order](talib-macdfix-avx2-block-trial-rejected-2026-12-03/baseline-r2-reverse.json)
- [Candidate, forward order](talib-macdfix-avx2-block-trial-rejected-2026-12-03/candidate-r1.json)
- [Candidate, reverse order](talib-macdfix-avx2-block-trial-rejected-2026-12-03/candidate-r2-reverse.json)
