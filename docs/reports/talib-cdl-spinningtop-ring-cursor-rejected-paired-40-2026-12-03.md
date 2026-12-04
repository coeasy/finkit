# CDLSPINNINGTOP ring-cursor optimization (rejected)

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change evaluated

Replaced `i % 10` with a fixed 10-slot ring cursor in the real-body rolling average. The formula, warm-up, and result allocation were unchanged. The targeted Release test `test_cdl_spinningtop` and the full TA-Lib golden-indicator test passed.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Latency reduction | Candidate faster | Baseline TA-Lib speedup | Candidate TA-Lib speedup |
|---:|---:|---:|---:|---:|---:|---:|
| 1K | 1.999 | 1.937 | 3.39% | 36/40 | 1.232× | 1.268× |
| 10K | 16.699 | 16.054 | 4.07% | 39/40 | 1.320× | 1.370× |
| 100K | 170.628 | 163.568 | 3.56% | 35/40 | 1.313× | 1.349× |
| 1M | 2256.978 | 2288.209 | -1.28% | 23/40 | 1.016× | 1.004× |

There were 0 API errors and 0 parity failures. Although all candidate medians narrowly beat TA-Lib, the 1M candidate was slower than the baseline and won only 23/40 paired rounds. The optimization was rejected for its unstable large-input regression; the modulo implementation was restored.

## Artifacts

- Baseline wheel SHA-256: `3FC141B8C6CF308D189E273451BF3616EFDE5414F9AE6CB6D1BF41E90818758A`
- Rejected candidate wheel SHA-256: `95D60BCB9C10536EE3FD7703499F92F6409930AA9B612740D44205952E6E1708`
- Raw paired data: [40-round machine summary](../../.codex-dist-perf/linux-cdl-spinningtop-paired40/results/summary.json)
