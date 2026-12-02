# MACD FMA recurrence trial

Date: 2026-12-01

The candidate added an FMA-specialized fused kernel for the fast EMA, slow EMA and signal EMA. It kept the existing seed and output order.

| Rows | Baseline median | Candidate median | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.531 us | 3.525 us | 10/20 | 0.669x |
| 100,000 | 474.991 us | 471.132 us | 11/20 | 0.871x |
| 1,000,000 | 4414.053 us | 4308.203 us | 10/20 | 0.693x |

API errors: 0; numeric parity failures: 0. The small and inconsistent paired gains did not justify adding a second MACD kernel; the candidate was reverted.

Raw measurements: `talib-macd-fma-trial-2026-12-01/summary.json`.
