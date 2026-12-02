# Full TA-Lib overlap diagnostic after ZLEMA and EFI FMA

Date: 2026-12-01

One-run diagnostic for locating slow cases. It covers 201 same-name Finkit/TA-Lib APIs at 1K, 100K and 1M rows (603 observations); the numbers are not the multi-round release gate.

- API errors: 0
- Numeric parity failures: 0
- Slower observations: 187/603 (80/201 at 1K, 45/201 at 100K, 62/201 at 1M)
- Geometric mean speedup: 1.3903x

The recent ZLEMA and EFI changes have dedicated 20-round paired reports. Single-run counts fluctuate with timer and host load and do not decide whether a candidate is retained. The current source still fails the requirement that every comparable API/size case beat TA-Lib.

## Slowest cases per size

### 1,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.514x |
| KC | 0.570x |
| CVI | 0.590x |
| RVI | 0.619x |
| MASSI | 0.649x |
| MACD | 0.658x |
| TSI | 0.658x |
| TRIX | 0.677x |
| STOCHRSI | 0.686x |
| DEMA | 0.690x |
| WCLPRICE | 0.693x |
| FRACTAL | 0.696x |
| AC | 0.700x |
| COPPOCK | 0.701x |
| T3 | 0.704x |

### 100,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.604x |
| CDLTRISTAR | 0.643x |
| MIDPOINT | 0.667x |
| COPPOCK | 0.700x |
| TSI | 0.706x |
| RVI | 0.712x |
| MEDPRICE | 0.727x |
| TSF | 0.729x |
| PERCENTRANK | 0.746x |
| MASSI | 0.754x |
| MAMA | 0.775x |
| CDL3OUTSIDE | 0.812x |
| CDLHARAMICROSS | 0.821x |
| ATR | 0.826x |
| TRIX | 0.830x |

### 1,000,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| HA | 0.549x |
| KDJ | 0.578x |
| ERI | 0.615x |
| SUPERTREND | 0.641x |
| RVI | 0.661x |
| TSF | 0.664x |
| CDLMORNINGSTAR | 0.664x |
| COPPOCK | 0.697x |
| VORTEX | 0.725x |
| MACDFIX | 0.735x |
| CDLEVENINGSTAR | 0.739x |
| CDLTRISTAR | 0.754x |
| MACD | 0.761x |
| CMF | 0.765x |
| CDL3INSIDE | 0.768x |
