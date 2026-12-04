# KAMA branchless efficiency-ratio trial — rejected (2026-12-04)

The candidate replaced the per-row efficiency-ratio conditions with
`abs(period_change) / max(volatility, abs(period_change))`, capped at 1.0.
This retained the clamp and flat-window behavior while attempting to remove
data-dependent branches. The installed candidate wheel was compared against
the same-source baseline for both KAMA20 formula and indicator paths.

## Verification

- Linux x86_64 / Fedora 44 under WSL2, AMD Ryzen 7 8700G.
- 40 alternating paired rounds for formula and indicator at 1K, 10K, 100K,
  and 1M rows.
- 0 API errors and 0 numeric/NaN-mask parity failures.
- Candidate wheel SHA-256:
  `d3d6f1f275b176492d9cf2ab29bda2dc971ca23b0227f6f5ae55b9ea6b75b2fc`.

| Path | Rows | Baseline median | Candidate median | Candidate slower | Candidate faster rounds | Candidate vs TA-Lib |
|---|---:|---:|---:|---:|---:|---:|
| Formula | 1,000 | 2.272 us | 2.330 us | 2.54% | 5/40 | 0.759x |
| Formula | 10,000 | 17.352 us | 18.080 us | 4.20% | 4/40 | 0.848x |
| Formula | 100,000 | 171.900 us | 179.380 us | 4.35% | 4/40 | 0.852x |
| Formula | 1,000,000 | 1,732.173 us | 1,806.443 us | 4.29% | 4/40 | 0.861x |
| Indicator | 1,000 | 2.225 us | 2.272 us | 2.10% | 11/40 | 0.780x |
| Indicator | 10,000 | 17.381 us | 18.037 us | 3.78% | 1/40 | 0.852x |
| Indicator | 100,000 | 176.100 us | 183.322 us | 4.10% | 6/40 | 0.853x |
| Indicator | 1,000,000 | 1,844.668 us | 1,920.671 us | 4.12% | 9/40 | 0.872x |

The branchless form regressed every case and was rejected; the original
efficiency-ratio conditions were restored. Raw paired measurements are in
[`summary.json`](talib-kama-branchless-er-paired-40-2026-12-04/summary.json).
