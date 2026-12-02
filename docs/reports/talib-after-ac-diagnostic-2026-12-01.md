# TA-Lib diagnostic after AC specialization — 2026-12-01

## Result

A one-round Linux x86_64 run of the current specialized AC wheel covered all 201 matched public APIs at 1K, 100K, and 1M rows (603 observations). It recorded zero API errors and zero parity failures. There were 191 observations slower than TA-Lib: 84 at 1K, 44 at 100K, and 63 at 1M. The per-observation geometric mean speedup was 1.3855×.

The three default AC observations passed in this diagnostic run:

| Rows | Finkit | TA-Lib | Speedup | Parity |
|---:|---:|---:|---:|---|
| 1,000 | 2.869 µs | 3.061 µs | 1.067× | pass |
| 100,000 | 185.777 µs | 293.166 µs | 1.578× | pass |
| 1,000,000 | 2,441.610 µs | 3,150.246 µs | 1.290× | pass |

This is consistent with the focused 20-round paired AC result in [the AC optimization report](talib-ac-optimization-2026-12-01.md). It is a triage run, not the strict multi-round release gate.

## Slowest cases in this diagnostic round

| API | Rows | Speedup |
|---|---:|---:|
| SUPERTREND | 1,000 | 0.486× |
| RMA | 1,000 | 0.496× |
| SMI | 1,000,000 | 0.496× |
| SMI | 1,000 | 0.511× |
| MACDFIX | 1,000,000 | 0.517× |
| MINMAX | 1,000,000 | 0.530× |
| SUPERTREND | 100,000 | 0.540× |
| SUPERTREND | 1,000,000 | 0.543× |
| ERI | 1,000,000 | 0.550× |
| CVI | 1,000,000 | 0.555× |

Full per-case measurements are in [the one-round JSON artifact](talib-after-ac-2026-12-01/all-current-public-overlap/r1.json). A 20-round current full-overlap run was stopped after the first full round because the core gate alone took over seven minutes and the full-overlap gate was progressing at roughly one round every two minutes. The earlier full 20-round report remains the multi-round baseline for unchanged functions; the focused AC 20-round result covers the changed default AC cases. The final release decision still requires the full multi-round gate after performance changes converge.

## Environment

- Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1.
- Installed candidate wheel loaded from an isolated site directory; it was built from the current AC-specialized worktree.
- Source base commit reported by the benchmark: `39de929711e5551ae99ded8d986eeff3d4ff73a3`; worktree contained local changes.
