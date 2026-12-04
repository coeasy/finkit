# ADOSC AVX2 money-flow calculation — 2026-12-01

## Change

For ADOSC(3, 10), AVX2 calculates four bars' independent high/low/close money-flow multipliers and volume products in parallel. Active lanes are blended so zero/negative/NaN ranges keep the existing skip behavior. Cumulative A/D and both EMA states are still updated sequentially, preserving their temporal order. The FMA-only and portable scalar kernels remain runtime fallbacks.

## 20-round wheel comparison

The baseline is the accepted FMA-only wheel; the candidate adds the AVX2 path. The paired latency reduction column is the median of per-round relative reductions, while the two latency columns are independent medians.

| Input length | Baseline median | Candidate median | Paired median reduction | Candidate faster rounds | Candidate / TA-Lib |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 2.761 µs | 1.548 µs | 23.5% | 19/20 | 1.221× |
| 10,000 | 16.441 µs | 11.530 µs | 28.5% | 19/20 | 1.283× |
| 100,000 | 179.941 µs | 126.521 µs | 29.8% | 19/20 | 1.446× |
| 1,000,000 | 2,519.104 µs | 2,161.950 µs | 13.3% | 19/20 | 0.982× |

All 20 rounds completed with 0 API errors and 0 parity failures. Keep this candidate: it improves every size and beats TA-Lib on 1K–100K. The 1M case remains 1.8% slower than TA-Lib and stays on the optimization list. Per-round data are in the paired directory.
