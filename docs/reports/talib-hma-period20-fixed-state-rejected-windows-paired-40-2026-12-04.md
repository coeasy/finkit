# HMA period-20 fixed-state candidate (rejected)

2026-12-04 Windows x86_64 paired benchmark against TA-Lib Python/C 0.8.1. The candidate specialized HMA's common period-20 path with const-sized WMA state and a fixed three-value ring. Forty alternating baseline/candidate pairs were measured at each input length.

| Input length | Existing median (µs) | Candidate median (µs) | Candidate change | Candidate speedup vs TA-Lib | Faster candidate rounds | Parity failures |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 3.2305 | 3.23075 | 0.008% slower | 1.3063× | 19/40 | 0 |
| 100,000 | 272.0489 | 274.6753 | 0.965% slower | 1.1432× | 18/40 | 0 |
| 1,000,000 | 3,731.5833 | 3,750.9500 | 0.519% slower | 1.2040× | 25/40 | 0 |

The candidate passed numeric parity but did not improve any median; it was reverted. This local Windows result does not replace the Linux installed-wheel release gate, which is still required to pass each case.
