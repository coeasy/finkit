# T3 FMA steady-state tail optimization

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change

Added an x86_64 runtime-dispatched FMA path for the steady-state tail after all six T3 EMA stages are seeded. The seed and warm-up calculations remain unchanged. The optimized path is used only when FMA is available and at least 256 output rows remain; other targets and shorter tails use the existing scalar path.

## Validation

- All four T3 Release unit tests passed.
- `golden_talib_all_indicators` passed with TA-Lib 0.8.1.
- 40 paired wheel rounds had 0 API errors and 0 parity failures.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Latency reduction | Candidate faster | Candidate TA-Lib speedup |
|---:|---:|---:|---:|---:|---:|
| 1K | 2.941 | 2.756 | 6.09% | 40/40 | 0.893× |
| 10K | 23.575 | 21.587 | 8.55% | 38/40 | 1.010× |
| 100K | 239.131 | 216.723 | 9.23% | 40/40 | 1.023× |
| 1M | 2930.773 | 2738.877 | 7.09% | 38/40 | 0.903× |

Retain the optimization because it improves on the previous Finkit implementation at every size with stable paired wins. T3 remains slower than TA-Lib at 1K and 1M, so this is not a release-gate pass.

## Artifacts

- Baseline wheel SHA-256: `3FC141B8C6CF308D189E273451BF3616EFDE5414F9AE6CB6D1BF41E90818758A`
- Candidate wheel SHA-256: `B58FD7E11443C8EB631F6CEC359E6BE5DC8466C9775E5F7832FBFD1375DACCF2`
- Raw paired data: [40-round machine summary](../../.codex-dist-perf/linux-t3-fma-paired40/results/summary.json)
