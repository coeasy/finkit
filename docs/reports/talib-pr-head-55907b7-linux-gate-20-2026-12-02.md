# Linux installed-wheel TA-Lib strict gate — PR head 55907b7 (2026-12-02)

**Result: failed.** This 20-round installed-wheel run is the authoritative Linux result for source commit 55907b7ddcebd5acf7de53e37b437b5cee54a60a. Every case had zero API errors and zero parity failures, but strict per-case median speedup is required.

## Summary

| Suite | Cases | Slow median cases | Geometric mean speedup | Slow by size (1K / 10K / 100K / 1M) |
|---|---:|---:|---:|---|
| Public TA-Lib overlap | 603 | 140 | 1.513x | 57 / 0 / 35 / 48 |
| Formula/core | 160 | 30 | 1.325x | 12 / 5 / 6 / 7 |

A geometric mean above 1x does not waive the strict per-case requirement. Repeatable formula/core hotspots are ATR14 (four formula sizes), KAMA20 (four formula and four indicator sizes), and SAR (four indicator sizes).

## Slowest public cases

| Indicator | N | Median speedup vs TA-Lib |
|---|---:|---:|
| HA | 1,000,000 | 0.470x |
| CVI | 1,000 | 0.606x |
| SUPERTREND | 1,000 | 0.612x |
| RVI | 1,000,000 | 0.674x |
| ERI | 1,000,000 | 0.679x |
| RVI | 1,000 | 0.682x |
| SMI | 1,000,000 | 0.690x |
| SUPERTREND | 100,000 | 0.694x |
| SUPERTREND | 1,000,000 | 0.696x |
| MACDFIX | 1,000,000 | 0.701x |
| RVI | 100,000 | 0.702x |
| KC | 1,000 | 0.716x |
| VORTEX | 1,000,000 | 0.760x |
| CDLTRISTAR | 1,000,000 | 0.773x |
| KDJ | 1,000 | 0.776x |
| TRIX | 1,000 | 0.780x |
| CDLTRISTAR | 1,000 | 0.780x |
| CDLTRISTAR | 100,000 | 0.782x |
| WCLPRICE | 1,000 | 0.786x |
| HMA | 100,000 | 0.790x |
| RMA | 1,000 | 0.791x |
| HMA | 1,000,000 | 0.791x |
| MEDPRICE | 1,000 | 0.792x |
| SMI | 1,000 | 0.794x |
| HMA | 1,000 | 0.794x |

## Formula/core slow cases

| Kind | Indicator | N | Median speedup vs TA-Lib |
|---|---|---:|---:|
| formula | ATR14 | 1,000 | 0.823x |
| formula | KAMA20 | 1,000 | 0.826x |
| indicator | KAMA20 | 1,000 | 0.847x |
| formula | ATR14 | 1,000,000 | 0.852x |
| indicator | SAR | 1,000 | 0.902x |
| indicator | SAR | 100,000 | 0.906x |
| indicator | TEMA20 | 1,000 | 0.906x |
| indicator | SAR | 1,000,000 | 0.908x |
| indicator | ATR14 | 1,000 | 0.924x |
| indicator | SAR | 10,000 | 0.931x |
| formula | STD20 | 1,000 | 0.939x |
| formula | KAMA20 | 10,000 | 0.954x |
| indicator | MACD | 1,000 | 0.957x |
| indicator | KAMA20 | 10,000 | 0.959x |
| formula | KAMA20 | 1,000,000 | 0.963x |
| indicator | KAMA20 | 1,000,000 | 0.963x |
| indicator | TRANGE | 100,000 | 0.963x |
| formula | RSI14 | 1,000 | 0.963x |
| formula | ATR14 | 10,000 | 0.964x |
| indicator | KAMA20 | 100,000 | 0.970x |
| formula | KAMA20 | 100,000 | 0.970x |
| indicator | DEMA20 | 1,000 | 0.977x |
| indicator | BBANDS20 | 1,000 | 0.980x |
| indicator | ATR14 | 10,000 | 0.983x |
| indicator | ATR14 | 100,000 | 0.987x |
| formula | ATR14 | 100,000 | 0.989x |
| indicator | ATR14 | 1,000,000 | 0.989x |
| indicator | RSI14 | 1,000 | 0.991x |
| indicator | MACD | 1,000,000 | 0.996x |
| indicator | ADOSC | 1,000,000 | 0.999x |

Runner: Linux x86_64 / Ubuntu 22.04, Python 3.12.16, NumPy 2.3.3, TA-Lib Python/Core 0.8.1. Workflow run: 46874381016. Artifact SHA-256: 082b1ec7557fd7d355e497fe6880cd427b490c936769a6331b1e22ee4f06ea6c.

Full slow-case medians, timing ranges, and round counts are in the machine report [JSON](talib-pr-head-55907b7-linux-gate-20-2026-12-02.json).
