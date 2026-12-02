# Full TA-Lib diagnostic after TSI, MASSI and MINMAX optimizations

Date: 2026-12-01. One pass over 201 matched APIs at 1K, 100K and 1M rows.

- Observations: 603; API errors: 0; parity failures: 0.
- Slow observations: 182/603 (83/41/58 by size).
- Geometric mean TA-Lib/Finkit speed ratio: 1.4043x.
- Single-run locator only; the strict release gate requires paired multi-round medians.

## Slowest observations by size

### 1,000 rows

| API | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.522x |
| KC | 0.580x |
| CVI | 0.582x |
| MASSI | 0.627x |
| RVI | 0.630x |
| COPPOCK | 0.647x |
| TSI | 0.662x |
| MEDPRICE | 0.675x |
| ZLEMA | 0.681x |
| MACD | 0.683x |
| EFI | 0.685x |
| TSF | 0.687x |
| WCLPRICE | 0.693x |
| RMA | 0.712x |
| CMOU | 0.734x |

### 100,000 rows

| API | TA-Lib / Finkit |
| --- | ---: |
| SUPERTREND | 0.615x |
| RVI | 0.625x |
| TSI | 0.711x |
| ZLEMA | 0.738x |
| TSF | 0.739x |
| MASSI | 0.746x |
| COPPOCK | 0.746x |
| HMA | 0.767x |
| EFI | 0.781x |
| CDLTRISTAR | 0.790x |
| ATR | 0.799x |
| CDL3OUTSIDE | 0.820x |
| CDLMATCHINGLOW | 0.827x |
| CDL3INSIDE | 0.832x |
| TRIX | 0.840x |

### 1,000,000 rows

| API | TA-Lib / Finkit |
| --- | ---: |
| HA | 0.491x |
| HMA | 0.541x |
| ERI | 0.544x |
| MINMAX | 0.564x |
| CDLMATCHINGLOW | 0.590x |
| ZLEMA | 0.630x |
| SUPERTREND | 0.637x |
| MACDFIX | 0.663x |
| TSF | 0.678x |
| RVI | 0.680x |
| COPPOCK | 0.709x |
| TSI | 0.718x |
| CDLTRISTAR | 0.732x |
| MACD | 0.734x |
| EFI | 0.734x |

Full measurements: [JSON](talib-after-tsi-uninit-diagnostic-2026-12-01.json).
Focused paired reports: [TSI](talib-tsi-uninit-output-optimization-2026-12-01.md), [MASSI](talib-massi-uninit-output-optimization-2026-12-01.md), [MINMAX](talib-minmax-fused-avx2-optimization-2026-12-01.md).
