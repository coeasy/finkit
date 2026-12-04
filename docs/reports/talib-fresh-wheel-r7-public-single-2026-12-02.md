# TA-Lib public overlap scan — r7 wheel

Date: 2026-12-02<br>
Wheel SHA-256: `47B4D204FD53E213C65E9BE406D02909BD0AC2192F9B2EE42749176DE03177C0`<br>
Extension SHA-256: `4B34D67844B79F2016B29F75CA6E35B33D9DF83B77564530149E0F82550337E4`

## Scope and result

Ran `scripts/benchmark_talib_all_current_gate.py` on all 201 same-name public APIs at 1K, 100K and 1M rows: 603 observations. There were **0 API errors and 0 parity failures**. A single scan found three 100K rows below 1.0×; this is a locator run, not a release decision.

| API | Rows | Finkit | TA-Lib | Speedup |
|---|---:|---:|---:|---:|
| `CDLUNIQUE3RIVER` | 100K | 211.77 µs | 163.92 µs | 0.7741× |
| `CDLEVENINGSTAR` | 100K | 323.54 µs | 263.06 µs | 0.8131× |
| `CDLMORNINGSTAR` | 100K | 280.48 µs | 252.11 µs | 0.8989× |

The three rows were subsequently checked in 20 alternating paired rounds at all three sizes. All nine medians were above 1.0×; see [the candlestick focus report](talib-fresh-wheel-r7-candlestick-focus-paired-20-2026-12-02.md). This scan therefore did not identify a stable public slow case.

Machine-readable results: [JSON](talib-fresh-wheel-r7-public-single-2026-12-02.json).

## Release status

The scan and focus results do not replace the full 603-row × 20-round public release gate. Do not treat this wheel as released until that gate and the current core/formula gate are complete.
