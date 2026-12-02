# MINMAX fused AVX2 optimization

Date: 2026-12-01

## Change

For the 30-period MINMAX path on x86_64 AVX2 systems with at least 16,384
observations, compute minimum and maximum prefix/suffix scans from shared
input vector loads. NaN detection returns to the existing compatibility path.
The short-input path is unchanged.

## Paired benchmark

20 paired rounds against the previous MINMAX implementation; output and
per-round measurements are in
[talib-minmax-fused-avx2-trial-2026-12-01/summary.json](talib-minmax-fused-avx2-trial-2026-12-01/summary.json).

| Rows | Prior median | Candidate median | Latency change | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1.732 us | 1.763 us | 0.5% slower | 7/20 | 0.928x |
| 100,000 | 307.499 us | 286.806 us | 5.6% faster | 15/20 | 1.134x |
| 1,000,000 | 5,001.995 us | 4,739.586 us | 4.7% faster | 18/20 | 0.540x |

Numeric parity: 0 failures. The fused path is retained for long inputs because
the paired gain is consistent at both measured long sizes. MINMAX remains
slower than TA-Lib at 1,000 and 1,000,000 rows; this change does not meet the
overall strict performance gate by itself.
