# FOSC invariant-division hoist (2026-12-03)

## Change

FOSC's regression period and denominator are constant for the whole call, but
the output loop performed two floating-point divisions on every row. The
implementation now computes `1 / div` and `1 / period` once before the loop and
multiplies by those reciprocals. The rolling-moment recurrence, periodic
rebase, warm-up, and exceptional-value behavior are unchanged.

## Correctness

- `golden_talib_all_indicators` passed in the Release Rust test build (1 test).
- Installed-wheel comparisons reported zero API errors and zero parity or
  NaN-mask failures in both candidate runs and the post-full-gate focused run.
- Maximum absolute difference from TA-Lib in the second candidate run was
  `5.25e-11` at 1M rows.
- `cargo fmt --all -- --check` and `git diff --check` passed.

## Paired performance

Linux x86_64, Debian 12, AMD Ryzen 7 8700G, Python 3.13.18, NumPy 2.5.3,
TA-Lib Python/C 0.8.1. Each row is the median of 30 rounds with a 100 ms target.
Baseline and candidate install order was reversed between pairs.

| Rows | Baseline A | Candidate A | Faster vs baseline | Baseline B | Candidate B | Faster vs baseline |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 3.74 us | 2.85 us | 23.8% | 3.72 us | 2.94 us | 21.0% |
| 100,000 | 316.83 us | 238.46 us | 24.7% | 326.41 us | 242.39 us | 25.7% |
| 1,000,000 | 3,548.45 us | 2,653.41 us | 25.2% | 3,537.67 us | 2,657.16 us | 24.9% |

The two candidate runs beat TA-Lib at all three lengths (1.25x/1.35x/1.28x and
1.25x/1.37x/1.29x). An additional isolated run immediately after the full
gate also measured 1.25x/1.37x/1.29x.

## Full public gate

The candidate wheel's 20-round, 10 ms full gate covered 201 APIs at 1K, 100K,
and 1M rows: 603 observations, zero API errors, zero parity failures, and a
1.4571x geometric mean. It still had 147 observations slower than TA-Lib
(52/33/62 by length), so the release gate remains red. FOSC was faster in that
run at 1K and 100K but showed a 0.876x outlier at 1M. The isolated 30-round
run directly afterward measured FOSC at 1.294x at 1M; retain the optimization
based on the two reversed-order pairs and the isolated recheck, while tracking
the short-target full-gate variance. The full gate's slow-count increase at
1M and decrease at shorter lengths also means its aggregate change is not
attributed to FOSC alone.

The machine-readable measurements are in this directory: `baseline-r1.json`,
`baseline-r2.json`, `candidate-r1.json`, `candidate-r2.json`,
`full-gate20-10ms.json`, and `focused-after-full-gate.json`.

Baseline wheel SHA-256: `0615BFAEAB467D6E2B787E5306D3E0251785B86251F19DE28D72AD27C2D17A12`.
Candidate wheel SHA-256: `013548EA7BF49594B98FF361A9C134F67721E2EE9F41C6D4DD8DBD3E8343BF7B`.

## Formula/core gate

The separate Release formula/core gate completed 20 rounds × 160 cases (3,200
observations) at 1K/10K/100K/1M rows: zero API errors, zero parity failures,
and a 1.3013x geometric mean speedup. It still has 24 case medians slower than
TA-Lib: 7 formula cases and 17 indicator cases. The slow list is concentrated
in ATR14, KAMA20, SAR, short-input RSI/STD/DEMA/TEMA/BBANDS, and MACD. FOSC is
not in this 160-case subset; its direct public API is covered by the 603-case
gate and focused measurements above. The strict formula/core gate therefore
also remains red.

The separate formula/core run summaries and per-round JSON are under
`formula-core-20/`.
