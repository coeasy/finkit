# ZLEMA warm-up-only output initialization

Date: 2026-12-01

## Change

The allocated-array API now writes NaN only to the warm-up prefix, then writes each valid ZLEMA value once. The caller-owned `zlema_into` API still initializes its complete output before writing results, preserving its full-write contract.

## Paired benchmark

20 paired rounds against the prior MINMAX-parallel candidate:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.543 us | 2.447 us | 3.9% | 16/20 | 0.695x |
| 100,000 | 203.654 us | 192.790 us | 5.4% | 19/20 | 0.783x |
| 1,000,000 | 2786.875 us | 2317.380 us | 16.9% | 18/20 | 0.724x |

API errors: 0; numeric parity failures: 0. The optimization is retained. ZLEMA remains slower than TA-Lib at all three benchmark sizes, so it remains on the slow-case list.

Raw paired measurements: `talib-zlema-warmup-only-trial-2026-12-01/summary.json`.
