# ATR zero-range SIMD normalization trial — rejected (2026-12-04)

## Candidate

The AVX2 true-range kernel normalized signed-zero results with a final
`MAXPD(+0)` and removed zero-range lanes from the scalar compatibility mask.
Unordered inputs still used the existing scalar fallback. This aimed to remove
one comparison and mask merge per four bars while preserving positive-zero
output.

Candidate wheel SHA-256:
`13cfdc68211306b1062947d3872f5080c69819ef4c8d3a71a5e84c929fe63904`.

## Verification

- Linux x86_64 / Fedora 44 under WSL2; Release wheel; TA-Lib 0.8.1.
- Formula and indicator ATR14 at 1K, 10K, 100K, and 1M rows; 40 alternating
  paired rounds per case.
- ATR zero-range positive-zero regression passed.
- 0 API errors and 0 TA-Lib parity failures.
- Raw results: [`summary.json`](talib-atr-zero-range-normalize-paired-40-v2-2026-12-04/summary.json).

Positive paired latency reduction means the candidate was faster:

| Path | Rows | Baseline median (μs) | Candidate median (μs) | Paired latency reduction | Candidate faster rounds | Candidate / TA-Lib |
|---|---:|---:|---:|---:|---:|---:|
| Formula | 1K | 1.475 | 1.491 | -0.96% | 13/40 | 0.847× |
| Formula | 10K | 8.919 | 8.898 | +0.19% | 23/40 | 0.975× |
| Formula | 100K | 86.966 | 87.589 | -0.46% | 19/40 | 0.990× |
| Formula | 1M | 1101.332 | 1119.544 | +0.46% | 20/40 | 1.018× |
| Indicator | 1K | 1.339 | 1.342 | -0.26% | 18/40 | 0.948× |
| Indicator | 10K | 8.796 | 8.809 | -0.55% | 17/40 | 0.986× |
| Indicator | 100K | 89.760 | 88.911 | -0.15% | 19/40 | 0.991× |
| Indicator | 1M | 1194.227 | 1215.273 | -2.23% | 13/40 | 1.032× |

## Decision

Reject and restore the original zero-range fallback. Improvements were below
0.5% where present, most paired cases regressed, and no case won more than
23/40 rounds. The trial did not close the short and medium ATR gaps to TA-Lib.
The previously existing positive-zero regression remains in the test suite.
