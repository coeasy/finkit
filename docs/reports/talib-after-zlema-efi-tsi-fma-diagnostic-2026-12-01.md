# TA-Lib overlap diagnostic after TSI FMA

Date: 2026-12-01

One-run locator for the current candidate wheel. Coverage is 201 same-name public APIs at 1K, 100K and 1M rows (603 observations). These counts fluctuate with system load and are not the release gate.

- API errors: 0
- Numeric parity failures: 0
- Slower observations: 190/603 (83/201 at 1K, 44/201 at 100K, 63/201 at 1M)
- Geometric mean speedup: 1.3806x

Dedicated 20-round paired measurements show stable improvements for ZLEMA, EFI and TSI; this full single run remains a locator only. The latest source still has multiple slow cases and has not passed the strict all-cases performance gate.

## Slowest cases by size

### 1,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.517x |
| CMF | 0.541x |
| KC | 0.565x |
| RVI | 0.617x |
| MASSI | 0.649x |
| COPPOCK | 0.666x |
| TSF | 0.677x |
| MACD | 0.700x |
| MEDPRICE | 0.704x |
| WCLPRICE | 0.705x |
| CVI | 0.705x |
| ACCBANDS | 0.715x |
| RMA | 0.716x |
| CMOU | 0.735x |
| TRIX | 0.739x |

### 100,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| MASSI | 0.576x |
| RVI | 0.592x |
| SUPERTREND | 0.625x |
| COPPOCK | 0.706x |
| TSF | 0.747x |
| CDLTRISTAR | 0.759x |
| HMA | 0.778x |
| CDLDOJI | 0.787x |
| CDLIDENTICAL3CROWS | 0.800x |
| CDL3OUTSIDE | 0.800x |
| CDL3INSIDE | 0.818x |
| ATR | 0.821x |
| CDLMATCHINGLOW | 0.823x |
| CDLHARAMICROSS | 0.836x |
| TRIX | 0.838x |

### 1,000,000 rows

| Function | TA-Lib / Finkit |
| --- | ---: |
| HA | 0.486x |
| ERI | 0.525x |
| MASSI | 0.529x |
| MACDFIX | 0.563x |
| RVI | 0.591x |
| CDLTASUKIGAP | 0.614x |
| CDL3INSIDE | 0.632x |
| DONCHIAN | 0.652x |
| COPPOCK | 0.663x |
| MACD | 0.664x |
| SUPERTREND | 0.672x |
| CDLMORNINGSTAR | 0.682x |
| TSI | 0.689x |
| ACCBANDS | 0.702x |
| SMI | 0.719x |
