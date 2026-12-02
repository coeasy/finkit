# TSI output initialization optimization

Date: 2026-12-01

## Change

TSI initializes only its warm-up prefix to NaN. Every post-warm-up output
slot is explicitly written as either the computed ratio or NaN, preserving
flat-series and non-finite behavior while avoiding a full-array prefill.

## Paired benchmark

20 paired rounds against the prior implementation:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.092 us | 2.964 us | 4.5% | 20/20 | 0.653x |
| 100,000 | 241.737 us | 229.604 us | 5.7% | 20/20 | 0.724x |
| 1,000,000 | 3214.484 us | 2688.460 us | 15.8% | 18/20 | 0.674x |

API errors: 0; numeric parity failures: 0. The change is retained due to
consistent reductions at all tested sizes, including a 15.8% median reduction
at one million rows. TSI remains slower than TA-Lib; this change alone does
not satisfy the strict gate.
