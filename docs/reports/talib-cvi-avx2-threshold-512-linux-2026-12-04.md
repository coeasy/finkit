# CVI AVX2 threshold optimization (2026-12-04)

## Change

For the common `CVI(high, low, 10, 10)` call, lower the AVX2 four-row prefix-scan dispatch threshold from 16,384 to 512 rows. Other parameter combinations and CPUs without AVX2 keep their existing paths.

## Matched benchmark

The baseline and candidate wheels were built from source commit `0ab0abdc5eaad0da5774ceb72a6d7dd0c2162236` with the same release configuration. The only source difference was the dispatch threshold. Measurements used alternating 40-round comparisons against TA-Lib 0.8.1; every round checked API errors and numerical parity.

| Rows | Old threshold median | 512 threshold median | Candidate faster rounds | Candidate / TA-Lib |
|---:|---:|---:|---:|---:|
| 1,000 | 2.832 μs | 1.712 μs | 40/40 | 1.176× |
| 100,000 | 120.651 μs | 120.627 μs | 16/40 | 1.395× |
| 1,000,000 | 1,531.514 μs | 1,533.858 μs | 20/40 | 1.160× |

The 1K path improves by about 39.5%. The 100K and 1M changes are within measurement noise. All three candidate medians are faster than TA-Lib in this environment. There were zero API errors and zero parity failures.

The threshold boundary was checked in 20 alternating rounds. The candidate was faster in all 20 rounds at every size: 512 (1.726 → 1.116 μs), 513 (1.670 → 1.120 μs), 1,024 (2.894 → 1.767 μs), 4,096 (9.732 → 5.341 μs), 8,192 (19.121 → 10.204 μs), and 16,383 (37.933 → 19.244 μs). There were zero API errors and zero parity failures.

## Reproduction and artifacts

- Platform: Fedora 44 under WSL2, x86_64, AMD Ryzen 7 8700G; Python 3.14.10, NumPy 2.5.5, TA-Lib 0.8.1, rustc 1.100.0.
- Exact baseline wheel SHA-256: `566f90d442475912c481b1863fa64966e4cb591cf16ca04b51932fb4c214770b`.
- Candidate wheel SHA-256: `d200de83adbdd7446ca73ee066e3ab875349e4976cf711336af092e1227d5bb9`.
- Reproduce the main comparison with `scripts/benchmark_talib_paired_candidates.py --names CVI --sizes 1000 100000 1000000 --rounds 40 --family public-overlap` and the two wheel install directories recorded in the run setup.
- [40-round machine summary and raw rounds](talib-cvi-avx2-threshold-512-exact-linux-2026-12-04/summary.json)
- [20-round boundary summary and raw rounds](talib-cvi-avx2-threshold-boundary-linux-2026-12-04/summary.json)

This is a localized CVI result on one AVX2 host. It does not establish the full TA-Lib performance gate or replace the required whole-surface release run.
