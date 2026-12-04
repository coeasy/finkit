# T3 FMA output-polynomial optimization (rejected)

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change evaluated

Replaced the four-term T3 output polynomial in the FMA steady-state helper with a nested `mul_add` chain. The six EMA recurrence stages were unchanged. The targeted T3 Release tests and the full TA-Lib golden-indicator test passed, with 0 API errors and 0 parity failures in paired runs.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Candidate latency reduction | Candidate faster | Candidate TA-Lib speedup |
|---:|---:|---:|---:|---:|---:|
| 1K | 2.802 | 2.959 | -5.57% | 4/40 | 0.845× |
| 10K | 21.656 | 23.255 | -7.04% | 2/40 | 0.933× |
| 100K | 217.748 | 235.499 | -7.55% | 2/40 | 0.956× |
| 1M | 2716.249 | 2876.780 | -6.11% | 6/40 | 0.856× |

The FMA polynomial was consistently slower than the previously accepted recurrence-only FMA path, and slower than TA-Lib at every size. It was reverted; retain the recurrence-only FMA implementation.

## Artifacts

- Baseline wheel SHA-256: `B58FD7E11443C8EB631F6CEC359E6BE5DC8466C9775E5F7832FBFD1375DACCF2`
- Rejected candidate wheel SHA-256: `2B512015EF8CD144EA4FCCB54488FD8C24F75E42149F89BE354713AEE307789A`
- Raw paired data: [40-round machine summary](../../.codex-dist-perf/linux-t3-fma-polynomial-paired40/results/summary.json)
