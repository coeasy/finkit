# MEDPRICE direct-output binding trial

## Change tested

The generated Python `MEDPRICE` binding was changed to write directly into an uninitialized result buffer using the existing `medprice_into` kernel, avoiding the intermediate `Array1` result. The candidate retained the existing public Python wrapper and input conversion behavior.

## Paired result

Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1; 20 alternating baseline/candidate rounds, with numerical parity checked against TA-Lib.

| Rows | Baseline median (µs) | Candidate median (µs) | Paired latency change | Candidate faster rounds | Candidate vs TA-Lib |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.804 | 0.816 | 0.1% slower | 9/20 | 0.643× |
| 100,000 | 22.460 | 21.856 | 0.9% faster | 10/20 | 1.206× |
| 1,000,000 | 1,340.462 | 1,292.799 | 2.1% faster | 12/20 | 1.092× |

API errors: **0**. Parity failures: **0**.

## Decision

**Rejected and reverted.** There is no stable improvement at 1K or 100K; the 1M change is small and won only 12 of 20 rounds. The trial did not improve the 1K MEDPRICE case that is slower than TA-Lib. Raw paired data are in [`summary.json`](talib-medprice-into-paired-20-2026-12-01/summary.json).
