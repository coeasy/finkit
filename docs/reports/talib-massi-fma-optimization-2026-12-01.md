# MASSI FMA recurrence optimization

Date: 2026-12-01

## Change

The two EMA recurrences in MASSI use an x86 FMA-specialized helper when at least 256 outputs remain after warm-up. Input validation, both SMA seeds, ratio ring ordering, output initialization and error paths are shared with the scalar implementation.

## Paired benchmark

20 paired rounds against the TSI-FMA candidate before MASSI FMA:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.179 us | 2.910 us | 8.0% | 16/20 | 0.700x |
| 100,000 | 263.469 us | 209.936 us | 21.3% | 18/20 | 0.836x |
| 1,000,000 | 3013.488 us | 2520.486 us | 12.8% | 17/20 | 0.779x |

API errors: 0; numeric parity failures: 0. The candidate is retained. MASSI still needs further optimization to beat TA-Lib at every benchmark size.

Raw paired measurements: `talib-massi-fma-trial-2026-12-01/summary.json`.
