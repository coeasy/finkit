# HMA FMA trial rejected

Date: 2026-12-03<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1<br>
Measurement: 40 alternating paired wheel rounds at 1K, 10K, 100K, and 1M rows

## Change tested

Added a runtime-dispatched x86_64 FMA path for the three weighted rolling sums in the finite-input Hull Moving Average (HMA) kernel. The scalar implementation remained the fallback for CPUs without FMA and for non-finite input.

## Validation

- Targeted HMA release tests passed, including the compact-output/materialized-composition comparison.
- `golden_talib_all_indicators` passed against TA-Lib 0.8.1.
- All 40 paired rounds completed with 0 API errors and 0 parity failures.

## Paired results

Positive latency reduction means the candidate beat the accepted baseline. TA-Lib speedup below 1.0x means Finkit was slower.

| Rows | Baseline median (µs) | Candidate median (µs) | Latency reduction | Candidate faster | Candidate / TA-Lib |
|---:|---:|---:|---:|---:|---:|
| 1K | 4.126 | 4.127 | -0.73% | 15/40 | 0.792x |
| 10K | 37.870 | 38.158 | -0.60% | 16/40 | 0.788x |
| 100K | 393.853 | 390.882 | +0.32% | 22/40 | 0.794x |
| 1M | 4818.845 | 4770.393 | +0.27% | 20/40 | 0.717x |

The small large-array median improvements did not produce stable paired wins. The 1K and 10K medians regressed, and all four sizes remained slower than TA-Lib. The FMA experiment was therefore rejected and removed from the working implementation.

## Artifacts

- Candidate wheel SHA-256: `76D03CD24496E18FFDC045622941EACF341F47DED2FD3422E6EE30E3C560D2EE`
- Accepted baseline wheel SHA-256: `B58FD7E11443C8EB631F6CEC359E6BE5DC8466C9775E5F7832FBFD1375DACCF2`
- Raw paired rounds: [summary](../../.codex-dist-perf/linux-hma-fma-paired40/results/summary.json)
- Candidate wheel: `../../.codex-dist-perf/linux-hma-fma-candidate-dist/qx_finkit-0.7.0-cp38-abi3-manylinux_2_34_x86_64.whl`
