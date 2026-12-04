# Full TA-Lib overlap diagnostic after MINMAX parallel trial

Date: 2026-12-01

This is a one-run diagnostic for locating slow cases, not the release performance gate. It covers all 201 Finkit APIs with same-name TA-Lib references at 1K, 100K, and 1M rows (603 observations).

- API errors: 0
- Numeric parity failures: 0
- Cases slower than TA-Lib: 184/603 (80/201 at 1K, 43/201 at 100K, 61/201 at 1M)
- Geometric mean speedup: 1.3858x

One-run latencies can be noisy; the previous full 20-round gate remains the multi-round reference until the current source is remeasured. The MINMAX parallel path is a local improvement and does not pass the all-cases gate.

## Slowest cases per size

### 1,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| TSI | 0.499x |
| SUPERTREND | 0.512x |
| KC | 0.512x |
| DPO | 0.624x |
| MASSI | 0.627x |
| CVI | 0.645x |
| WCLPRICE | 0.645x |
| RVI | 0.650x |
| COPPOCK | 0.663x |
| ZLEMA | 0.667x |
| RVOL | 0.668x |
| TSF | 0.675x |
| EFI | 0.682x |
| KDJ | 0.697x |
| MACD | 0.698x |

### 100,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| TRANGE | 0.409x |
| SUPERTREND | 0.533x |
| COPPOCK | 0.703x |
| RVI | 0.703x |
| MASSI | 0.708x |
| TSI | 0.713x |
| ZLEMA | 0.742x |
| TSF | 0.748x |
| EFI | 0.769x |
| HMA | 0.771x |
| CDLTRISTAR | 0.783x |
| CDL3OUTSIDE | 0.796x |
| ATR | 0.818x |
| TRIX | 0.834x |
| CDLHARAMICROSS | 0.837x |

### 1,000,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| HA | 0.508x |
| ERI | 0.573x |
| CDLEVENINGSTAR | 0.612x |
| ZLEMA | 0.615x |
| SUPERTREND | 0.621x |
| TSF | 0.640x |
| TSI | 0.662x |
| MACDFIX | 0.681x |
| RVI | 0.686x |
| EFI | 0.699x |
| COPPOCK | 0.700x |
| CDLMORNINGSTAR | 0.705x |
| MACD | 0.718x |
| CDLTASUKIGAP | 0.732x |
| CDL3INSIDE | 0.733x |
