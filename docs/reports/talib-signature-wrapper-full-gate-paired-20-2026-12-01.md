# TA-Lib public API paired gate after Python signature specialization

Date: 2026-12-01<br>
Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1, Rust 1.98.1.

## Scope and method

This run compares the prior ATR-SIMD candidate package (generic wrapper,
baseline) with the current wrapper candidate package. It covers all 201 public functions shared with TA-Lib at
input lengths 1K, 100K, and 1M, with 20 alternating paired rounds: 12,060
observations per side. The candidate wrapper preserves argument signatures,
NumPy conversion, and exception translation. The raw per-round files and full
per-case medians are in
[`talib-signature-wrapper-full-gate-paired-20-2026-12-01/`](talib-signature-wrapper-full-gate-paired-20-2026-12-01/).

The extension binaries differ between the two sites (baseline SHA-256
`FD629A08F237BEBD0DFE458C25159C2EDF10675CE4EB8AA5C333810CA9C98657`,
candidate SHA-256
`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`). Thus
the candidate-vs-baseline latency delta is an end-to-end package comparison and
does **not** isolate the Python wrapper's effect. The candidate-vs-TA-Lib
parity and speed measurements remain valid for the current candidate. A
matched-binary wrapper-only paired benchmark is running separately.

## Results

| Input length | Baseline slower than TA-Lib | Candidate slower than TA-Lib | Median paired latency reduction |
|---:|---:|---:|---:|
| 1,000 | 68 / 201 | 50 / 201 | 6.48% |
| 100,000 | 2 / 201 | 2 / 201 | 0.48% |
| 1,000,000 | 2 / 201 | 2 / 201 | 0.55% |
| All 603 cases | 72 / 603 | 54 / 603 | 1.30% median per case |

The per-case geometric mean speedup versus TA-Lib was 1.7945× for the baseline
and 1.8431× for the candidate. There were **0 API errors and 0 parity failures**
in either 20-round run.

The current candidate remains slower on these cases (median speedup versus
TA-Lib):

- **1K (50 cases):** WAD 0.742×, MEDPRICE 0.756×, AVGPRICE 0.772×,
  CDLTASUKIGAP 0.774×, OBV 0.783×, NVI 0.809×, WMA 0.825×, ADR 0.826×,
  CUMSUM 0.836×, MIN 0.840×, CMF 0.842×, MAX 0.842×, CDL3OUTSIDE 0.845×,
  MIDPOINT 0.847×, SUB 0.859×, MULT 0.860×, ADD 0.861×, VWAP 0.862×,
  CMOU 0.863×, CDLENGULFING 0.864×, LINEARREG_SLOPE 0.871×,
  CDLMATCHINGLOW 0.871×, CVI 0.872×, ULTOSC 0.887×, RSI 0.895×,
  CDLHIKKAKE 0.905×, HA 0.906×, CDL3INSIDE 0.909×, LN 0.927×,
  CDLSTICKSANDWICH 0.931×, ACOS 0.934×, BBANDS 0.939×, AO 0.939×,
  LOG10 0.941×, BETA 0.950×, CDLEVENINGDOJISTAR 0.955×, COPPOCK 0.957×,
  ASIN 0.960×, ATAN 0.966×, SIN 0.966×, VAR 0.974×, TRANGE 0.975×,
  EXP 0.976×, RVOL 0.981×, TAN 0.988×, COS 0.990×, STOCHRSI 0.990×,
  MINMAX 0.995×, SINH 0.997×, and AD approximately 1.000×.
- **100K (2 cases):** ULTOSC 0.932×; OBV 0.995×.
- **1M (2 cases):** ULTOSC 0.961×; COPPOCK 0.997×.

## Decision

The current candidate strict release gate **fails**: 54 of 603 public API/size
medians are slower than TA-Lib. This run does not cover the separate
formula/core gate, whose most recent complete result was 15 of 160 cases
slower. Do not release v0.7.0 until both gates pass and the factor-library
correctness, rights-status, and package checks are complete.

Machine-readable results: [`summary.json`](talib-signature-wrapper-full-gate-paired-20-2026-12-01/summary.json).
