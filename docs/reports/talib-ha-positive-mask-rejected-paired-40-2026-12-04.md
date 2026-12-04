# Heikin–Ashi positive-finite SIMD mask trial — rejected (2026-12-04)

The candidate replaced repeated per-vector finite/nonzero checks with a
combined positive-and-finite lane mask. Non-positive, NaN, and infinite rows
still fall back to the scalar recovery path. Baseline and candidate were built
from the same working tree with only this AVX2 guard change.

## Verification

- Linux x86_64 / Fedora 44 under WSL2, AMD Ryzen 7 8700G.
- Installed-wheel `HA` benchmark, 40 alternating paired rounds at 1K, 100K,
  and 1M rows.
- 0 API errors and 0 numeric/NaN-mask parity failures.
- Candidate wheel SHA-256:
  `f476d441937b1ae29b9f37faae014ea2e8718d6e410090f681bf22b33474d7fd`.

| Rows | Baseline median | Candidate median | Change by medians | Candidate faster rounds | Candidate vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.128 us | 2.174 us | 2.17% slower | 8/40 | 0.974x |
| 100,000 | 615.004 us | 612.878 us | 0.35% faster | 24/40 | 1.066x |
| 1,000,000 | 7,082.025 us | 7,114.309 us | 0.46% slower | 19/40 | 0.585x |

The single 100K improvement was within run-to-run noise; the 1K and 1M
medians regressed and the candidate did not improve the 1M release-gate
outcome. It was rejected and the original finite/nonzero guard restored. Raw
paired data are in
[`summary.json`](talib-ha-positive-mask-paired-40-2026-12-04/summary.json).
