# MASSI output initialization optimization

Date: 2026-12-01

## Change

MASSI writes every output from its lookback onward. Allocate the output without
a full-array NaN fill and initialize only the prefix that remains NaN; the
existing EMA and rolling-sum recurrence is unchanged.

## Paired benchmark

20 paired rounds against the previous implementation:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.154 us | 3.042 us | 3.4% | 20/20 | 0.652x |
| 100,000 | 227.605 us | 212.751 us | 5.8% | 19/20 | 0.764x |
| 1,000,000 | 3023.994 us | 2498.957 us | 16.5% | 19/20 | 0.700x |

API errors: 0; numeric parity failures: 0. The change is retained due to
consistent reductions, especially at one million rows. MASSI remains slower
than TA-Lib in these measurements; the full-library strict gate is not met.
