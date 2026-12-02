# TSF reverse-weight recurrence optimization

Date: 2026-12-01

## Change

The batch TSF kernel now uses TA-Lib's reversed rolling weights and update
identity (`sum_xy += sum_y - period * old`). It reseeds the weighted sums every
32 windows to bound accumulated rounding drift. The output remains the
one-step-ahead regression forecast; the update does not affect the streaming
TSF implementation.

The comparison used installed abi3 wheels on Linux x86_64, 20 alternating
paired rounds, the same reciprocal-optimized source as baseline, and the
default TSF period for 1K, 100K, and 1M input sizes. Each call checked outputs
against TA-Lib 0.8.1.

## Result

| Rows | Prior median | Candidate median | Reduction vs prior | Faster rounds | Finkit / TA-Lib speedup |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.147 us | 2.106 us | 33.3% | 20/20 | 1.082x |
| 100,000 | 256.000 us | 144.339 us | 43.3% | 20/20 | 1.464x |
| 1,000,000 | 3,066.016 us | 1,926.932 us | 37.1% | 20/20 | 1.199x |

API errors: 0. TA-Lib parity failures: 0. The focused Rust TSF suite passed
7/7, and the TA-Lib golden integration suite passed 28/28. An initial version
without periodic reseeding failed the long-sequence golden tolerance and was
not accepted; adding the reseed restored all golden checks.

Raw paired measurements: [paired benchmark directory](talib-tsf-reverse-reseed-paired-20-2026-12-01/).
