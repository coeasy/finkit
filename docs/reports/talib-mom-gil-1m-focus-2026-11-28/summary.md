# TA-Lib full overlap gate: 10-round median

- Environment: Windows-11-10.0.22631-SP0; CPU `AMD64 Family 25 Model 117 Stepping 2, AuthenticAMD`; Python 3.13.13 | packaged by conda-forge | (main, Apr  8 2026, 01:56:49) [MSC v.1944 64 bit (AMD64)]; NumPy 2.5.3; TA-Lib 0.8.1 / 0.8.1 (Sep 21 2026 16:39:26); Finkit 0.6.0
- Cases per round: 1; observations per round: 1; total paired observations: 10.
- API errors: 0; parity failures: 0.
- Geometric mean of per-observation median speedups: 1.003407×.
- Normalized speedup is TA-Lib/reference latency divided by Finkit latency; values above 1 mean Finkit was faster.

## Per-round geometric means

| Round | Geometric mean | Observations |
|---:|---:|---:|
| 1 | 0.998803× | 1 |
| 2 | 1.014329× | 1 |
| 3 | 1.301752× | 1 |
| 4 | 0.905542× | 1 |
| 5 | 0.970985× | 1 |
| 6 | 1.085599× | 1 |
| 7 | 1.007881× | 1 |
| 8 | 0.997609× | 1 |
| 9 | 0.998933× | 1 |
| 10 | 1.031453× | 1 |

## Median observations at or below TA-Lib speed

None.

## All per-case medians

| Kind | API/formula | Rows | Median speedup | Faster rounds | Median Finkit (µs) | Median reference (µs) | Range |
|---|---|---:|---:|---:|---:|---:|---:|
| indicator | MOM | 1000000 | 1.00340727× | 5/10 | 1108.587 | 1115.920 | 0.905542–1.301752× |

## Rejected GIL-threshold candidate

This wheel was built with `fast_mom10` holding the GIL through 1,048,576 rows (rather than the existing 262,144-row threshold). The ten-run MOM@1M median was 1.00340727×, with 5/10 faster rounds and no parity failures. The existing threshold's ten-run result from the same benchmark script was 1.00704448×, 8/10 faster rounds, and 1,095.282 µs median Finkit latency versus 1,108.587 µs for the candidate. These runs were separate, so this is a directional comparison; the candidate showed no improvement and was reverted. Candidate wheel SHA-256: `2A214D4039675AE627F8594CFC638837F5BDC775815BE4229CAD29110FE8AFAC`.
