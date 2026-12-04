# Matched-binary Python wrapper benchmark

Date: 2026-12-01<br>
Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1.

## Method

The generic wrapper from the checked-in base commit and the current
signature-specialized wrapper were run against the **same** Finkit extension
binary (SHA-256
`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`). The
15 APIs were selected from the preceding slow-case triage and measured at
1K/100K/1M for 20 alternating paired rounds (45 API/size cases). The benchmark
had 0 API errors and 0 parity failures.

## Results

| Input length | Median latency reduction across APIs | Lower candidate median | Cases winning at least 18/20 rounds | Still slower than TA-Lib |
|---:|---:|---:|---:|---:|
| 1,000 | 13.94% | 15/15 | 15/15 | 15/15 |
| 100,000 | 1.28% | 14/15 | 0/15 | 0/15 |
| 1,000,000 | 0.67% | 8/15 | 0/15 | 0/15 |

At 1K, the wrapper change improves every selected API and wins at least 18 of
20 paired rounds for every API. It narrows the short-array gap but does not
close it. Long-array gains are small and not consistently repeatable, although
all selected APIs remain faster than TA-Lib at those sizes.

Machine-readable results: [`summary.json`](talib-signature-wrapper-matched-core-paired-20-2026-12-01/summary.json).
