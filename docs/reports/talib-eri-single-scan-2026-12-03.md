# ERI single-pass finite validation (2026-12-03)

## Change

The ordinary ERI path previously scanned the complete `close` input for
non-finite values, then read it again for the EMA recurrence. Validation now
happens while seeding and updating the EMA. It still returns the first invalid
index and leaves the leading-warmup fallback unchanged. The recurrence and
FMA arithmetic are unchanged.

## Measurement

- Debian 12 x86_64 container on AMD Ryzen 7 8700G; Python 3.13.18;
  TA-Lib Python/C 0.8.1.
- `scripts/benchmark_talib_current_20round_gate.py --only ERI --rounds 30
  --target-us 100000`; all three sizes, zero API errors and zero numeric or
  NaN-mask parity failures in all four runs.
- The source-only change was built into the candidate wheel. Baseline is the
  prior wheel with MASSI split but without ERI single-pass validation.
- Order: baseline r1 → candidate r1 → candidate r2 → baseline r2.
  Per-run rows are in `talib-eri-single-scan-2026-12-03/{baseline,candidate}/`.

| Rows | Baseline r1 | Candidate r1 | Change | Baseline r2 | Candidate r2 | Change |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.369 us | 2.329 us | 1.7% faster | 2.285 us | 2.175 us | 4.8% faster |
| 100,000 | 336.998 us | 306.817 us | 9.0% faster | 319.208 us | 301.360 us | 5.6% faster |
| 1,000,000 | 5,122.649 us | 4,476.970 us | 12.6% faster | 4,725.940 us | 4,353.098 us | 7.9% faster |

The two order-reversed comparisons show lower Finkit medians at all sizes. The
1M-row candidate improves consistently, but remains slower than TA-Lib:
0.614x and 0.698x in the two runs. It is an accepted throughput improvement,
not a release-gate pass.

The new Rust regression checks NaN and infinity at seed and steady-state
positions and confirms the first reported index. The 603-case public gate has
since been rerun on this ERI candidate: 145/603 cases remain slow, with zero
errors or parity failures. The separate 160-case formula/core gate remains
open; see [the current full gate report](talib-full-after-eri-single-scan-2026-12-03.md).

| Wheel | SHA-256 |
| --- | --- |
| Baseline | `346B2F5E710AC512A530FD161A837095584C702532D9FFF3BB23F038B225131B` |
| Candidate | `9F7EC7E6EE2C22662778629CD578C4477954DB2C13E7485CBC8365A9A1110E78` |
