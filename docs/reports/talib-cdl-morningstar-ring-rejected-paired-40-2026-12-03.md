# CDLMORNINGSTAR rolling-ring optimization (rejected)

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change evaluated

Replaced the materialized candle-body vector and full-array finite scan with a 12-element ring holding the three overlapping 10-bar body windows. The optimized path preserved the finite-input output against the reference implementation on a 4,096-row deterministic sample and fell back to the reference for NaN/Inf. The targeted tests and full TA-Lib golden-indicator test passed.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Latency reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 1.675 | 1.831 | -9.29% | 0/40 | 0.970× |
| 10K | 12.634 | 15.103 | -19.75% | 0/40 | 0.981× |
| 100K | 134.460 | 151.164 | -12.42% | 1/40 | 0.989× |
| 1M | 2020.095 | 1701.980 | 14.53% | 39/40 | 0.895× |

There were 0 API errors and 0 parity failures. The large-input allocation reduction did not offset extra per-row ring bookkeeping at 1K–100K, and the candidate remained slower than TA-Lib at every size. The candidate was rejected and the implementation restored. Do not include this change in a release candidate.

## Artifacts

- Baseline wheel SHA-256: `3FC141B8C6CF308D189E273451BF3616EFDE5414F9AE6CB6D1BF41E90818758A`
- Rejected candidate wheel SHA-256: `DD6FA90FE724AA30CF38FE89E94BC6948AD35FD442DE372CF07AAD231C65D7D1`
- Raw paired data: [40-round machine summary](../../.codex-dist-perf/linux-cdl-morningstar-paired40/results/summary.json)
