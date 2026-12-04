# Candlestick steady-state candidate repeat (2026-11-28)

## Measurement

Windows 11 x86_64, Python 3.13.13, NumPy 2.5.3, release wheel rebuilt from
the current worktree, TA-Lib Python/C 0.8.1. The focused public-API benchmark
ran five independent processes at 100K and 1M inputs. Speedup is
`TA-Lib elapsed / Finkit elapsed`; values above 1 mean Finkit is faster.

## Accepted changes

`CDLINNECK` now handles the initial rolling-average state separately and
starts its steady-state loop at the first eligible candle. The update order for
the rolling sums is unchanged.

`CDLMATCHINGLOW` no longer scans all High/Low rows before computing its rolling
range average. Long inputs use a five-slot stack ring and compute each incoming
range once. If a non-finite range appears, the implementation falls back to the
reference calculation so NaN and infinity behavior stays unchanged.

| Function | Size | Before median (range) | After median (range) | Median speedup change |
| --- | ---: | ---: | ---: | ---: |
| CDLINNECK | 100K | 0.88× (0.87–0.88) | 1.31× (1.30–1.32) | +49% |
| CDLINNECK | 1M | 1.04× (1.03–1.07) | 1.58× (1.57–1.60) | +52% |
| CDLMATCHINGLOW | 100K | 0.83× (0.82–0.85) | 1.07× (1.07–1.10) | +29% |
| CDLMATCHINGLOW | 1M | 1.02× (1.01–1.02) | 1.41× (1.40–1.42) | +38% |

The before values are five-run measurements of the prior wheel; the after
values are five-run measurements of the rebuilt candidate. All focused runs
had matching output masks and passed the gate's numeric parity check. Rust
regressions cover the candlestick rules and the non-finite fallback. The latest
full 603-observation report is
[`talib-all-current-gate-2026-11-28-final-candidates.json`](talib-all-current-gate-2026-11-28-final-candidates.json):
0 API errors, 0 parity failures, 1.897× geometric mean, with 13 single-run
observations below 1.0×. Strict per-observation release gate remains red.

## Rejected MAX/MIN experiment

A fixed stack-backed monotonic queue was tested for long small-window extrema.
It preserved parity but regressed substantially: at 100K, MAX/MIN took about
302/282 µs versus TA-Lib's 68/69 µs; at 1M, about 3.64/3.60 ms versus
1.54/1.60 ms. The queue path and its test were removed. The accepted source
continues to use the existing block-extrema kernel.

A separate AVX2 NaN-check candidate for NVI/PVI was also rejected. It preserved
parity but ran about 9 times slower at 100K and 6 times slower at 1M because
the scalar recurrence still had to extract each lane. The original unrolled
recurrence remains in the accepted source.

Five-run triage of the latest wheel shows these remaining medians below 1.0×:

| Function | Size | Median speedup | Range |
| --- | ---: | ---: | ---: |
| CDLTASUKIGAP | 100K | 0.99× | 0.95–0.99× |
| MAX | 100K | 0.94× | 0.91–0.95× |
| MIN | 100K | 0.94× | 0.61–0.95× |
| NVI | 100K | 0.88× | 0.88–0.90× |
| WAD | 100K | 0.99× | 0.98–1.01× |
| NVI | 1M | 0.95× | 0.93–0.99× |

ULTOSC at 1M had a 1.00× median with a 0.94–1.03× range. ACCBANDS, TAN,
CVI, DONCHIAN, and SUPERTREND single-run misses were not stable in repeated
measurements. The strict full gate still checks every observation and remains
the release requirement.
