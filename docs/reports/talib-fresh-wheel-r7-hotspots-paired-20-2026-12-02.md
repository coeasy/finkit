# TA-Lib hotspot comparison — r7 wheel

Date: 2026-12-02<br>
Wheel SHA-256: `47B4D204FD53E213C65E9BE406D02909BD0AC2192F9B2EE42749176DE03177C0`<br>
Extension SHA-256: `4B34D67844B79F2016B29F75CA6E35B33D9DF83B77564530149E0F82550337E4`

## Scope and result

Twenty alternating paired rounds compared the r7 installed wheel with TA-Lib 0.8.1 for COPPOCK, SUPERTREND and ULTOSC at 1K, 100K and 1M rows. Both error and parity counts were zero. All nine per-case median speedups exceeded 1.0×.

| API | 1K | 100K | 1M |
|---|---:|---:|---:|
| `COPPOCK` | 1.608× | 1.423× | 1.246× |
| `SUPERTREND` | 1.356× | 1.579× | 1.770× |
| `ULTOSC` | 1.252× | 1.090× | 1.058× |

COPPOCK's fixed-period path writes into a pre-sized uninitialized output buffer, eliminating per-row `Vec::push` bookkeeping. The Python SuperTrend compatibility call now returns its direction as `int32`, matching TA-Lib's output dtype and avoiding an f64 direction buffer. ULTOSC carries the prior close forward instead of reloading it for each row.

The “bounded finite scan” SuperTrend experiment was rejected: despite passing correctness tests, its 100K performance fell to 0.862× TA-Lib because the pre-scan cost exceeded the branch savings. It was removed before building r7.

Full round data: [machine summary](talib-fresh-wheel-r7-hotspots-paired-20-2026-12-02/summary.json).
