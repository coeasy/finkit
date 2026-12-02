# TA-Lib candlestick focus — r7 wheel

Date: 2026-12-02<br>
Wheel SHA-256: `47B4D204FD53E213C65E9BE406D02909BD0AC2192F9B2EE42749176DE03177C0`<br>
Extension SHA-256: `4B34D67844B79F2016B29F75CA6E35B33D9DF83B77564530149E0F82550337E4`

## Scope and result

Twenty alternating paired rounds compared CDLUNIQUE3RIVER, CDLEVENINGSTAR and CDLMORNINGSTAR with TA-Lib 0.8.1 at 1K, 100K and 1M rows. There were **0 API errors and 0 parity failures**. All nine per-case median speedups exceeded 1.0×.

| API | 1K | 100K | 1M |
|---|---:|---:|---:|
| `CDLUNIQUE3RIVER` | 2.422× | 3.027× | 1.314× |
| `CDLEVENINGSTAR` | 1.557× | 1.557× | 1.095× |
| `CDLMORNINGSTAR` | 1.952× | 2.161× | 1.427× |

These paired results resolve the three sub-1.0× rows found by the r7 single scan as timing noise rather than stable regressions.

Full round data: [machine summary](talib-fresh-wheel-r7-candlestick-focus-paired-20-2026-12-02/summary.json).
