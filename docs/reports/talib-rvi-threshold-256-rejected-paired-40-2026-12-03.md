# RVI 256-row fast-path threshold rejected

Date: 2026-12-03<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1<br>
Measurement: 40 alternating paired wheel rounds at 1K, 10K, 100K, and 1M rows

## Change tested

Lowered the finite-input incremental rolling-variance path threshold from 4,096 to 256 rows. The path does not pre-scan the full input and falls back to the established reference implementation when it encounters non-finite input or unstable arithmetic.

## Validation

- The rolling-variance reference test passed at 1K and 4K rows for five parameter pairs.
- `golden_talib_all_indicators` passed against TA-Lib 0.8.1.
- All 40 paired rounds completed with 0 API errors and 0 parity failures.

## Paired results

| Rows | Baseline median (µs) | Candidate median (µs) | Latency reduction | Candidate faster | Candidate / TA-Lib |
|---:|---:|---:|---:|---:|---:|
| 1K | 4.833 | 4.862 | -0.82% | 14/40 | 0.759x |
| 10K | 44.339 | 44.469 | -0.16% | 18/40 | 0.761x |
| 100K | 453.904 | 453.785 | +0.05% | 20/40 | 0.769x |
| 1M | 5396.432 | 5421.639 | -0.18% | 19/40 | 0.698x |

The candidate did not produce a stable improvement; the 1K median regressed and the 100K gain was negligible. All four sizes remained slower than TA-Lib. The threshold change was reverted to 4,096 rows. The expanded regression test retains its 1K fixture alongside the long-input path coverage.

## Artifacts

- Candidate wheel SHA-256: `D6010CAB785BD7519674A391254BC636838C8023B2ACA1D539D3BF315E17594B`
- Accepted baseline wheel SHA-256: `B58FD7E11443C8EB631F6CEC359E6BE5DC8466C9775E5F7832FBFD1375DACCF2`
- Raw paired rounds: [summary](../../.codex-dist-perf/linux-rvi-threshold-paired40/results/summary.json)
- Candidate wheel: `../../.codex-dist-perf/linux-rvi-threshold-candidate-dist/qx_finkit-0.7.0-cp38-abi3-manylinux_2_34_x86_64.whl`
