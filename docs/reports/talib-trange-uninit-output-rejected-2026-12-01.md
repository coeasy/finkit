# TRANGE uninitialized-output trial

Date: 2026-12-01

## Change under evaluation

Replaced the zero-filled result allocation with an uninitialized allocation before `trange_into` writes every output slot. The candidate was compared against the prior MINMAX-parallel wheel in 20 paired rounds at each input size.

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 0.734 us | 0.733 us | -0.4% | 9/20 | 0.888x |
| 100,000 | 32.674 us | 32.254 us | 1.6% | 13/20 | 1.020x |
| 1,000,000 | 1001.484 us | 1030.719 us | -2.9% | 7/20 | 1.029x |

API errors: 0; numeric parity failures: 0. The middle-size gain was small and inconsistent across sizes; the candidate was slower at 1M. The change was reverted, so it is not part of the current source.

Raw paired measurements: `talib-trange-uninit-output-trial-2026-12-01/summary.json`.
