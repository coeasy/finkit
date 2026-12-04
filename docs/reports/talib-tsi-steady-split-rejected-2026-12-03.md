# TSI steady-state loop split (rejected, 2026-12-03)

## Candidate

The trial kept the existing ordered EMA seeding through the combined lookback,
then used a separate loop for the four steady-state EMA updates. This removed
the seed-count branches from later rows without changing the formula.

The targeted Rust TSI tests passed (7 passed). Four installed-wheel benchmark
runs also reported zero API errors and zero parity failures.

## Paired measurement

Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib Python/C 0.8.1; 30 alternating
rounds at 1K, 100K, and 1M rows. Order was candidate, baseline, baseline,
candidate.

| Rows | Baseline Finkit median (µs) | Candidate median (µs) | Candidate latency change |
| ---: | ---: | ---: | ---: |
| 1,000 | 2.13 | 2.34 | 10.1% slower |
| 100,000 | 169.92 | 189.36 | 11.4% slower |
| 1,000,000 | 1,901.38 | 2,117.74 | 11.4% slower |

The regression was consistent at all three sizes, so the loop split was
removed. The current code retains the earlier implementation.

## Raw runs

- [Baseline, forward order](talib-tsi-steady-split-rejected-2026-12-03/baseline-r1.json)
- [Baseline, reverse order](talib-tsi-steady-split-rejected-2026-12-03/baseline-r2-reverse.json)
- [Candidate, forward order](talib-tsi-steady-split-rejected-2026-12-03/candidate-r1.json)
- [Candidate, reverse order](talib-tsi-steady-split-rejected-2026-12-03/candidate-r2-reverse.json)
