# EMA result-allocation path: matched-binary paired benchmark

Date: 2026-12-01<br>
Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1.

The float64 public `ema(..., out=None)` path now returns the result from the
native `_fast_ema` entry point instead of allocating a NumPy result in Python
and calling `_fast_ema_into`. The float32 path and caller-owned `out=` path
remain unchanged. Baseline and candidate used the same Finkit extension
binary (SHA-256
`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`).

The release-core suite measured EMA20 indicators and the representative
`EMA(CLOSE,20)` formula at 1K/10K/100K/1M in 20 alternating paired rounds.
There were **0 API errors and 0 parity failures**.

| EMA20 case | Rows | Old path | Candidate | Candidate faster than TA-Lib |
|---|---:|---:|---:|---:|
| Indicator | 1,000 | 1.881 µs | 1.596 µs | 2.5687× |
| Indicator | 10,000 | 7.195 µs | 6.961 µs | 5.5840× |
| Indicator | 100,000 | 65.102 µs | 65.181 µs | 6.0246× |
| Indicator | 1,000,000 | 1,217.620 µs | 1,237.350 µs | 4.1706× |
| Formula | 1,000 | 1.680 µs | 1.680 µs | 2.4126× |
| Formula | 10,000 | 7.405 µs | 7.456 µs | 5.2767× |
| Formula | 100,000 | 68.146 µs | 70.039 µs | 5.6061× |
| Formula | 1,000,000 | 1,239.955 µs | 1,202.460 µs | 4.1466× |

For the indicator, the candidate reduced the 1K median by 15.4% and won 18/20
paired rounds. Larger indicator-size deltas were within normal measurement
variation. The formula timings do not use this Python indicator wrapper and
serve as a control; their small changes are benchmark noise. Both cases were
faster than TA-Lib at every measured size.

Machine-readable results:
[`summary.json`](talib-ema-output-allocation-paired-20-2026-12-01/summary.json).
