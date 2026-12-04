# Current TA-Lib public overlap diagnostic (2026-12-02)

## Scope and result

This is a **single-round locator**, not the strict release gate. It uses the current package-level Python source (`__init__.py` SHA-256 `645E53DBEF1A27376567C907B7E8731A87F0C31007E75F74C94AC70A3C14521E`) and the matched Windows native extension SHA-256 `96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`, with TA-Lib Python/C 0.8.1. Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, Ryzen CPU family/model 25/117.

The run covers 201 public APIs at 1K/100K/1M (603 observations), with **0 API errors and 0 parity failures**. The geometric mean speedup is 1.8484×, but **52/603 one-round observations are slower**: 47 at 1K, 2 at 100K, and 3 at 1M. The geometric mean does not override the per-case failures. These counts need multi-round confirmation before making a release decision.

## Slow observations

### 1,000 rows (47 slow)

| API | Finkit / TA-Lib speed |
|---|---:|
| AVGPRICE | 0.762× |
| BETA | 0.953× |
| MEDPRICE | 0.772× |
| MIDPOINT | 0.833× |
| OBV | 0.789× |
| RSI | 0.893× |
| TRANGE | 0.974× |
| VAR | 0.980× |
| WMA | 0.993× |
| VWAP | 0.873× |
| ADR | 0.833× |
| AO | 0.947× |
| CMOU | 0.875× |
| CVI | 0.859× |
| NVI | 0.818× |
| RVOL | 0.991× |
| WAD | 0.729× |
| CMF | 0.828× |
| COPPOCK | 0.961× |
| HA | 0.904× |
| BBANDS | 0.926× |
| LINEARREG_SLOPE | 0.876× |
| MAX | 0.849× |
| MIN | 0.840× |
| MINMAX | 0.996× |
| STOCHRSI | 0.993× |
| ULTOSC | 0.878× |
| ACOS | 0.935× |
| ASIN | 0.968× |
| ATAN | 0.979× |
| COS | 0.987× |
| EXP | 0.984× |
| LN | 0.949× |
| LOG10 | 0.945× |
| SIN | 0.966× |
| TAN | 0.993× |
| ADD | 0.878× |
| MULT | 0.889× |
| SUB | 0.876× |
| CDL3INSIDE | 0.928× |
| CDL3OUTSIDE | 0.843× |
| CDLENGULFING | 0.794× |
| CDLEVENINGDOJISTAR | 0.985× |
| CDLHIKKAKE | 0.895× |
| CDLMATCHINGLOW | 0.870× |
| CDLSTICKSANDWICH | 0.932× |
| CDLTASUKIGAP | 0.774× |

### 100,000 rows (2 slow)

| API | Finkit / TA-Lib speed |
|---|---:|
| OBV | 0.995× |
| ULTOSC | 0.929× |

### 1,000,000 rows (3 slow)

| API | Finkit / TA-Lib speed |
|---|---:|
| VAR | 0.975× |
| COPPOCK | 0.988× |
| CDLLONGLINE | 0.939× |

## Interpretation and next work

The current short-array failures span price/volume transforms, several rolling indicators, math operators/transforms, and seven candlestick APIs. The remaining 100K/1M cases are OBV, ULTOSC, VAR, COPPOCK, and CDLLONGLINE. This separates small-call overhead work from long-series kernel work; each optimization still needs parity plus alternating multi-round measurements.

The current Python wrapper source matches the working-tree source. The native binary is the previously built 2026-12-01 release candidate, not a build from the current source snapshot. A fresh Rust extension build was attempted, but Cargo dependency resolution stalled on the configured Tsinghua mirror and the available offline caches were incomplete. The run therefore validates the wrapper snapshot against that matched candidate binary; it does not certify that a wheel built from every dirty Rust source file is ready to publish.

Raw machine-readable observations: [`talib-current-matched-dec02-diagnostic.json`](talib-current-matched-dec02-diagnostic.json).
