# Current core/formula TA-Lib gate (2026-12-02)

## Scope and method

Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1. The current package-level Python source SHA-256 is `645E53DBEF1A27376567C907B7E8731A87F0C31007E75F74C94AC70A3C14521E`; the native extension SHA-256 is `96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`. Both paired package slots used this same candidate so the run could collect 20 alternating measurements of the current implementation against TA-Lib. The raw benchmark reports 32 formula/indicator names over 1K/10K/100K/1M, 160 cases and 3,200 observations; API errors: 0, parity failures: 0.

## Results

The geometric mean speedup is 1.9114×. The strict per-case gate **fails**: 10/160 medians are at or below 1.0× (1K: 8, 10K: 1, 100K: 1, 1M: 0). The core/formula cases are an independent gate from the 603-case public API sweep.

| Kind | Case | Rows | Median speedup vs TA-Lib |
|---|---|---:|---:|
| formula | MA20 | 1,000 | 0.9685× |
| formula | RSI14 | 1,000 | 0.8752× |
| indicator | AD | 1,000 | 0.9992× |
| indicator | BBANDS20 | 1,000 | 0.9474× |
| indicator | MIDPOINT14 | 1,000 | 0.8499× |
| indicator | OBV | 1,000 | 0.7844× |
| indicator | OBV | 10,000 | 0.9613× |
| indicator | OBV | 100,000 | 0.9923× |
| indicator | RSI14 | 1,000 | 0.8957× |
| indicator | TRANGE | 1,000 | 0.9821× |

WMA20 passed at all four sizes (1K median 1.0089×); the previous WMA short-array failure is cleared on this candidate. Remaining work should prioritize OBV at 1K/10K/100K, MIDPOINT14 and RSI14 at 1K, then formula MA20/RSI14 and the borderline AD/TRANGE/BBANDS20 cases.

Machine-readable paired medians: [`summary.json`](talib-current-matched-core-paired-20-2026-12-02/summary.json).
