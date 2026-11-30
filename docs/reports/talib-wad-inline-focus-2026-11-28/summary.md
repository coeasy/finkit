# WAD ordered AVX2 focus (2026-11-28)

TA-Lib Python/C 0.8.1, Windows 11 x86_64, Python 3.13.13. Five fresh-process measurements compare the installed Finkit wheel with TA-Lib. The ordered AVX2 loop computes four bar deltas per dispatch and preserves the original scalar accumulation order.

| Input rows | Median TA-Lib / Finkit | Faster rounds | Parity |
|---:|---:|---:|---|
| 100,000 | 1.017× | 5/5 | All pass |
| 1,000,000 | 1.311× | 5/5 | All pass |

Raw rounds: [r1](r1.json), [r2](r2.json), [r3](r3.json), [r4](r4.json), [r5](r5.json).
