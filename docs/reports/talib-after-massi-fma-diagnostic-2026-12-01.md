# TA-Lib overlap diagnostic after MASSI FMA

Date: 2026-12-01

One-run locator for the current candidate wheel: 201 same-name public APIs × 1K/100K/1M rows = 603 observations. This is not the multi-round release gate.

- API errors: 0
- Numeric parity failures: 0
- Slower observations: 184/603 (84/201 at 1K, 43/201 at 100K, 57/201 at 1M)
- Geometric mean speedup: 1.3817x

The full one-run count is sensitive to system load. ZLEMA, EFI, TSI and MASSI have separate 20-round paired measurements. The current source still fails the strict requirement that every comparable function/size case beat TA-Lib; v0.7.0 remains gated.

## Slowest cases by size

### 1,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.550x |
| CVI | 0.562x |
| KC | 0.583x |
| SMI | 0.636x |
| RVI | 0.640x |
| MULT | 0.649x |
| DPO | 0.654x |
| MACD | 0.656x |
| COPPOCK | 0.662x |
| TSF | 0.671x |
| WCLPRICE | 0.672x |
| AVGPRICE | 0.693x |
| MEDPRICE | 0.708x |
| MASSI | 0.709x |
| ATR | 0.711x |

### 100,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.559x |
| RVI | 0.606x |
| COPPOCK | 0.672x |
| TSF | 0.722x |
| ATR | 0.735x |
| HMA | 0.765x |
| CDLTRISTAR | 0.782x |
| MASSI | 0.795x |
| CDLHARAMICROSS | 0.799x |
| CDL3INSIDE | 0.799x |
| PERCENTRANK | 0.806x |
| TRIX | 0.810x |
| TRANGE | 0.835x |
| ADOSC | 0.841x |
| FOSC | 0.844x |

### 1,000,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| HA | 0.487x |
| RVI | 0.539x |
| ERI | 0.583x |
| SMI | 0.592x |
| MACD | 0.610x |
| SUPERTREND | 0.637x |
| MACDFIX | 0.642x |
| CDLHARAMICROSS | 0.645x |
| COPPOCK | 0.701x |
| HMA | 0.713x |
| TYPPRICE | 0.716x |
| RVOL | 0.716x |
| CDLEVENINGSTAR | 0.731x |
| TSF | 0.738x |
| CDL3INSIDE | 0.757x |
