# Linux TA-Lib gate after ERI single-pass validation (2026-12-03)

## Result

Current Linux x86_64 wheel, including both the MASSI loop split and ERI
single-pass finite validation: 201 public same-name APIs × 3 input sizes × 20
alternating rounds against TA-Lib 0.8.1.

- 603/603 observations; 0 API errors; 0 parity failures.
- 145/603 case medians slower than TA-Lib, spanning 75 APIs.
- Slow observations by size: 1K 54, 100K 33, 1M 58.
- Geometric mean speedup: 1.46034x.
- Strict gate: **not passed**; every case median must exceed 1.0x.

Two sequential full runs on the same benchmark container measured 138 and
145 slow observations. This spread shows that the total count is sensitive to
runtime variation; use focused interleaved runs to assess individual changes.

## Slowest cases

| API | Rows | Finkit (us) | TA-Lib (us) | Speedup |
| --- | ---: | ---: | ---: | ---: |
| HA | 1,000,000 | 6,899.7 | 3,867.7 | 0.547x |
| ERI | 1,000,000 | 4,950.9 | 3,097.2 | 0.623x |
| MACDFIX | 1,000,000 | 3,786.3 | 2,549.4 | 0.673x |
| SUPERTREND | 1,000 | 3.9 | 2.6 | 0.673x |
| CDLEVENINGSTAR | 1,000,000 | 2,563.0 | 1,707.2 | 0.677x |
| CVI | 1,000 | 3.0 | 2.1 | 0.692x |
| MIN | 1,000,000 | 1,796.8 | 1,276.6 | 0.702x |
| TSI | 1,000,000 | 3,381.0 | 2,467.2 | 0.707x |
| KC | 1,000 | 5.7 | 4.1 | 0.719x |
| VORTEX | 1,000,000 | 6,012.4 | 4,447.6 | 0.725x |
| LINEARREG_SLOPE | 1,000,000 | 3,434.6 | 2,682.2 | 0.732x |
| RVI | 1,000 | 4.8 | 3.6 | 0.748x |

## ERI status

The current full gate reports ERI medians of 1.049x at 1K, 1.238x at 100K,
and 0.623x at 1M. The 1M case remains a release blocker. The focused
30-round reverse-order comparison against the pre-change wheel recorded an
8%–13% lower Finkit median at 1M with parity intact; see the
[focused report](talib-eri-single-scan-2026-12-03.md).

## Environment and artifact

- Debian 12 x86_64 container on AMD Ryzen 7 8700G; Python 3.13.18.
- TA-Lib Python/C 0.8.1.
- Candidate wheel SHA-256:
  `9F7EC7E6EE2C22662778629CD578C4477954DB2C13E7485CBC8365A9A1110E78`.
- Full machine data: [JSON](talib-full-after-eri-single-scan-2026-12-03.json).

The separate 160-case formula/core gate, cross-platform wheel checks, and
release review remain open. Do not publish v0.7.0.
