# HMA fused input-validation optimization

Date: 2026-12-01

## Change

Remove the separate full-length finite/range scan before the fused HMA path.
The fused pass now validates each input value as it consumes the series; if
it encounters a non-finite or unsafe value, it discards the partial buffer
and uses the established materialized compatibility path.

## Paired benchmark

20 paired rounds against the prior implementation:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 4.222 us | 4.286 us | -1.0% | 7/20 | 0.757x |
| 100,000 | 406.944 us | 392.451 us | 3.5% | 17/20 | 0.788x |
| 1,000,000 | 5256.660 us | 4821.480 us | 8.6% | 19/20 | 0.723x |

API errors: 0; numeric parity failures: 0. The path is retained for
long inputs; the 1,000-row case was 1.0% slower and does not use a
small-input-specific performance claim. HMA remains slower than TA-Lib at
the measured sizes.
