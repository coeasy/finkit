# Linux TA-Lib gate after MASSI loop split (2026-12-03)

## Scope and result

The installed Linux x86_64 wheel includes the current worktree's MASSI steady-
state loop split. The gate compares 201 public same-name APIs at 1K, 100K, and
1M rows, with 20 alternating rounds per case against TA-Lib 0.8.1.

- 603/603 observations; 0 API errors; 0 numeric or NaN-mask parity failures.
- 138/603 case medians are slower than TA-Lib, across 77 APIs.
- Slow observations by size: 1K 51, 100K 34, 1M 53.
- Geometric mean speedup: 1.47765x.
- Strict gate: **not passed**. Every case median must exceed 1.0x.

The prior full snapshot had 149 slow medians. The totals and geometric mean
shift between long sequential gate runs, so the difference cannot be attributed
to the MASSI change alone. The focused interleaved MASSI report isolates that
change; the overall suite remains red.

## Slowest cases

| API | Rows | Finkit (us) | TA-Lib (us) | Speedup |
| --- | ---: | ---: | ---: | ---: |
| ERI | 1,000,000 | 5,195.1 | 2,697.8 | 0.524x |
| HA | 1,000,000 | 6,956.7 | 4,002.6 | 0.571x |
| VORTEX | 1,000,000 | 5,229.9 | 3,433.9 | 0.662x |
| CDLEVENINGSTAR | 1,000,000 | 2,452.2 | 1,708.2 | 0.683x |
| SUPERTREND | 1,000 | 3.7 | 2.5 | 0.685x |
| MACDFIX | 1,000,000 | 3,507.6 | 2,426.6 | 0.694x |
| CDL3INSIDE | 100,000 | 369.8 | 282.3 | 0.694x |
| TSI | 1,000,000 | 3,235.5 | 2,253.9 | 0.696x |
| MIN | 1,000,000 | 1,513.7 | 1,081.8 | 0.712x |
| KC | 1,000 | 5.5 | 4.0 | 0.727x |
| CVI | 1,000 | 2.8 | 2.1 | 0.727x |
| LINEARREG_SLOPE | 1,000,000 | 2,889.4 | 2,086.3 | 0.727x |

## MASSI result

The current full gate reports 0.905x at 1K, 0.978x at 100K, and 1.001x at
1M; only 10/20 rounds at 1M were faster. Thus MASSI still fails its full-size
strict gate. The focused alternating candidate comparison shows a repeatable
roughly 5% reduction at 100K, while the 1M improvement is not stable enough to
claim as a win. See [the focused MASSI report](talib-massi-split-loop-2026-12-03.md).

## Environment and artifact

- Debian 12 x86_64 container on AMD Ryzen 7 8700G; Python 3.13.18.
- TA-Lib Python/C 0.8.1.
- Current candidate wheel SHA-256: `346B2F5E710AC512A530FD161A837095584C702532D9FFF3BB23F038B225131B`.
- Raw per-case data: [JSON](talib-full-after-massi-split-2026-12-03.json).

The separate 160-case formula/core strict gate, cross-platform wheel checks,
and remaining release review are still open. Do not publish v0.7.0.
