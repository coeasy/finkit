# MASSI steady-state loop split (2026-12-03)

## Change

Split the short MASSI initialization and warm-up loop from the steady-state
loop. The latter no longer checks the fast/slow seed boundaries on every row.
The EMA recurrence, FMA selection, validation order, ratio ring ordering, and
TA-Lib output values are unchanged.

## Measurement

- Linux x86_64, Debian 12 container; AMD Ryzen 7 8700G; Python 3.13.18;
  TA-Lib Python/C 0.8.1.
- `scripts/benchmark_talib_current_20round_gate.py --only MASSI --rounds 20
  --target-us 100000`; each run uses alternating Finkit/TA-Lib calls.
- Worktree revision `0ab0abdc` with the MASSI change uncommitted. Baseline and
  candidate wheels were built from the same worktree state except for this
  loop split. Their SHA-256 hashes are recorded below.
- Run order was baseline r1, candidate r1, candidate r2, baseline r2 to reduce
  sensitivity to monotonic machine drift. Full per-run rows are retained in
  `talib-massi-split-loop-2026-12-03/{baseline,candidate}/`.
- All four runs had zero API errors and zero numeric or NaN-mask parity
  failures.

| Rows | Baseline r1 | Candidate r1 | Change | Baseline r2 | Candidate r2 | Change |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.413 us | 2.475 us | 2.5% slower | 2.389 us | 2.372 us | 0.7% faster |
| 100,000 | 177.898 us | 169.091 us | 4.9% faster | 179.979 us | 169.436 us | 5.9% faster |
| 1,000,000 | 1,967.750 us | 1,790.992 us | 9.0% faster | 2,071.101 us | 2,046.860 us | 1.2% faster |

The two 100K comparisons consistently improve by about 5%. The 1M result is
positive but varies substantially between the two blocks, and 1K is within
noise. Keep the small steady-state change because it has a repeatable medium
input gain without a measured long-input regression; do not describe it as a
TA-Lib win.

## TA-Lib gate status

Candidate medians remain below TA-Lib at every size: 0.888x/0.897x at 1K,
0.987x/0.970x at 100K, and 0.925x/0.902x at 1M across the two runs. MASSI
therefore still fails the strict per-size gate. The 603-case full gate and the
separate 160-case formula/core gate have not been rerun on this updated source;
this change does not clear the v0.7.0 release block.

| Wheel | SHA-256 |
| --- | --- |
| Baseline | `0615BFAEAB467D6E2B787E5306D3E0251785B86251F19DE28D72AD27C2D17A12` |
| Candidate | `346B2F5E710AC512A530FD161A837095584C702532D9FFF3BB23F038B225131B` |
