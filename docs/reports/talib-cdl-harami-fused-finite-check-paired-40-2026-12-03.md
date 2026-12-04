# CDLHARAMI fused finite-check optimization

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change

Removed the full-array candle-body finite pre-scan from the finite fast path. The kernel now validates the 11 seeded bodies as it builds the initial long/short windows and checks each entering body during the steady-state scan. If it encounters NaN or infinity, it recomputes through the reference path. The seed bodies are reused to initialize both rolling averages. Replaced the fixed-period modulo cursor with a branch wrap.

The baseline wheel contains the previously accepted CDLTRISTAR, CDLHARAMICROSS, CDLIDENTICAL3CROWS and CDLTAKURI changes. Only CDLHARAMI differs.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Paired reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 2.479 | 1.947 | 21.54% | 40/40 | 1.270× |
| 10K | 21.448 | 15.982 | 25.54% | 40/40 | 1.360× |
| 100K | 211.982 | 161.612 | 23.77% | 40/40 | 1.366× |
| 1M | 2529.238 | 1880.838 | 25.61% | 40/40 | 1.200× |

Across 160 observations there were **0 API errors and 0 parity failures**. The candidate is faster than its baseline in every paired round and faster than TA-Lib at every tested size. The targeted Release tests and full TA-Lib golden comparison also passed, including a mid-stream NaN/Inf fallback regression case. Retain this change; the complete 603-case strict gate remains pending.

## Artifacts

- Baseline wheel SHA-256: `38FD048667F6CECFE163E1C18902C800166C27DE30D69BB026008F2660FC6B8E`
- Candidate wheel SHA-256: `3FC141B8C6CF308D189E273451BF3616EFDE5414F9AE6CB6D1BF41E90818758A`
- Per-round machine data: [paired summary and raw runs](talib-cdl-harami-fused-finite-check-paired-40-2026-12-03/summary.json)
