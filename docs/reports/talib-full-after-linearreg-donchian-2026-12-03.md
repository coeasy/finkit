# TA-Lib full gate after LINEARREG_SLOPE and DONCHIAN candidates (2026-12-03)

## Scope and result

Linux x86_64 installed wheel; 201 same-name public APIs × 1K/100K/1M rows;
20 alternating rounds per case; TA-Lib 0.8.1. The candidate wheel includes
the short-window linear-regression slope path and Donchian single-write output
buffers.

- 603/603 observations; 0 API errors; 0 parity failures.
- 148/603 medians slower than TA-Lib, spanning 78 APIs.
- Slow observations by size: 1K 55, 100K 33, 1M 60.
- Geometric mean speedup: 1.4638×.
- Gate: **not passed**; a slow median remains in the public overlap set.

## Slowest cases

| API | Rows | Finkit (µs) | TA-Lib (µs) | Speedup |
|---|---:|---:|---:|---:|
| HA | 1,000,000 | 6,725.590 | 3,730.340 | 0.556× |
| ERI | 1,000,000 | 5,075.854 | 2,808.328 | 0.558× |
| MIN | 1,000,000 | 1,592.325 | 974.195 | 0.617× |
| CDLSPINNINGTOP | 1,000,000 | 3,723.241 | 2,334.432 | 0.651× |
| VORTEX | 1,000,000 | 5,265.635 | 3,440.967 | 0.654× |
| TSI | 1,000,000 | 3,098.402 | 2,057.043 | 0.659× |
| SUPERTREND | 1,000 | 3.672 | 2.469 | 0.676× |
| CVI | 1,000 | 3.051 | 2.101 | 0.692× |
| CDLMORNINGSTAR | 1,000,000 | 2,326.577 | 1,533.851 | 0.694× |
| LINEARREG_SLOPE | 1,000,000 | 2,505.725 | 1,768.826 | 0.709× |
| FOSC | 1,000,000 | 5,521.660 | 3,909.413 | 0.711× |
| CDLEVENINGSTAR | 1,000,000 | 2,307.811 | 1,651.939 | 0.716× |
| KC | 1,000 | 5.551 | 4.118 | 0.736× |
| CDLTASUKIGAP | 1,000,000 | 2,235.492 | 1,689.378 | 0.745× |
| DONCHIAN | 1,000,000 | 10,190.474 | 7,660.272 | 0.747× |

The two targeted APIs improved against the prior full-gate snapshot
(LINEARREG_SLOPE@1M 0.663× → 0.709×; DONCHIAN@1M 0.736× → 0.747×), but
neither now beats TA-Lib at 1M. The overall slow-case count and geometric mean
are not release evidence of improvement: the gate remains red and the
measurements are sensitive to runner noise. Prioritize the larger repeated
deficits (HA, ERI, MIN, VORTEX, TSI, FOSC, Donchian) and short-array call costs.

Machine data: `.codex-dist-perf/linux-current-after-linreg-donchian-gate20-10ms.json`.
