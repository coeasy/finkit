# TSI FMA recurrence optimization

Date: 2026-12-01

## Change

On x86_64 with FMA and at least 256 post-warm-up outputs, TSI now uses a compile-time-specialized fused update for both momentum EMA pairs (signed and absolute). Seed accumulation, warm-up positions, output initialization, and the non-FMA scalar fallback are unchanged.

## Paired benchmark

20 paired rounds against the current pre-FMA EFI candidate:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.137 us | 2.484 us | 20.1% | 19/20 | 0.803x |
| 100,000 | 247.023 us | 191.337 us | 27.2% | 19/20 | 0.933x |
| 1,000,000 | 3098.635 us | 2295.129 us | 24.9% | 19/20 | 0.825x |

API errors: 0; numeric parity failures: 0. The FMA path is retained. TSI remains slower than TA-Lib at all three sizes, so the optimization does not meet the strict all-cases gate.

Raw paired measurements: `talib-tsi-fma-trial-2026-12-01/summary.json`.
