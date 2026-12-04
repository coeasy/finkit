# RVI short-input finite-kernel route

Accepted candidate measured on Windows x86_64 against TA-Lib Python/C 0.8.1 using 40 alternating baseline/candidate pairs. For inputs shorter than 4,096 bars, the implementation now uses the finite rolling-variance kernel already used for longer inputs. Non-finite input still falls back to the reference path.

| Input length | Baseline median (µs) | Candidate median (µs) | Paired median latency reduction | Candidate faster rounds | Candidate speedup vs TA-Lib | API errors | Parity failures |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 5.170 | 4.141 | 19.87% | 39/40 | 2.4361× | 0 | 0 |
| 100,000 | 348.600 | 348.615 | 0.56% | 23/40 | 2.6852× | 0 | 0 |
| 1,000,000 | 4,405.325 | 4,481.775 | 0.65% | 21/40 | 2.4836× | 0 | 0 |

The change materially improves the short-input case. At 100K and 1M the selected kernel is unchanged, so the small paired differences are treated as run noise. This Windows benchmark is not a substitute for the Linux installed-wheel release gate.
