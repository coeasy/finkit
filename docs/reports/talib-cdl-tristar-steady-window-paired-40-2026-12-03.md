# CDLTRISTAR steady-window optimization (accepted, 2026-12-03)

## Change

The former loop called a generic `RollingAverage<10>` and kept a three-slot
average-history array with modulo indexing on every row. The optimized loop
seeds the ten-range window once, then maintains its sum and ring cursor in the
steady-state loop. Two scalar values retain the average from two rows earlier,
which is the only historical average used by Tristar classification. The
rolling accumulation order, lookback, pattern predicates, and zero outputs are
unchanged.

## Correctness

- Release Rust test `patterns::candlestick::tests::test_cdl_tristar`: passed.
- Linux public API comparison: 40 paired rounds × four input sizes; 0 API
  errors and 0 numeric or NaN-mask parity failures.
- Benchmark environment: Linux x86_64 / WSL2, Python 3.13.18, NumPy 2.5.3,
  TA-Lib Python/C 0.8.1.

## Paired performance

Each pair ran both wheels in the same order block. Twenty pairs ran baseline
first and twenty ran candidate first. The table shows per-size medians over 40
pairs; negative latency change means the candidate is faster than baseline.

| Rows | Baseline (µs) | Candidate (µs) | Change vs baseline | Candidate wins | Candidate faster than TA-Lib | Median TA-Lib/Finkit speedup |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 4.367 | 3.119 | -29.27% | 39/40 | 39/40 | 1.116× |
| 10,000 | 40.768 | 28.014 | -31.02% | 40/40 | 39/40 | 1.148× |
| 100,000 | 416.810 | 283.466 | -31.62% | 40/40 | 38/40 | 1.145× |
| 1,000,000 | 4,385.918 | 3,065.761 | -30.66% | 39/40 | 37/40 | 1.069× |

All four candidate case medians are faster than TA-Lib. The selected four-size
aggregate gate passed in all 40 candidate runs; the baseline failed that gate
in all 40 runs.

## Artifacts

- Baseline wheel SHA-256: `013548EA7BF49594B98FF361A9C134F67721E2EE9F41C6D4DD8DBD3E8343BF7B`.
- Candidate wheel SHA-256: `82A32FFFD63EB4DD7E445EE4CE7626F197BFDAC7BB423C611D45864879B1BC1E`.
- All 80 run JSON files are under [`talib-cdl-tristar-paired-40-2026-12-03/`](talib-cdl-tristar-paired-40-2026-12-03/), split by installation order and wheel.
