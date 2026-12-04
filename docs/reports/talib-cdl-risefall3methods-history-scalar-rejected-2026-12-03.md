# CDLRISEFALL3METHODS scalar-history trial — rejected

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Trial

Replaced the five-slot modulo-indexed history of rolling body averages with four scalar delay slots. The candle predicates and generic rolling average were unchanged. Release unit test and the full TA-Lib golden comparison passed.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Paired reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 3.469 | 3.442 | 0.86% | 26/40 | 0.863× |
| 10K | 31.491 | 31.453 | -0.04% | 20/40 | 0.863× |
| 100K | 321.098 | 318.215 | 0.73% | 25/40 | 0.861× |
| 1M | 3443.696 | 3392.877 | 1.05% | 23/40 | 0.807× |

There were **0 API errors and 0 parity failures**, but no reliable performance improvement: paired wins are near random and the maximum median gain is only 1.05%. All four cases remain slower than TA-Lib. The scalar-history trial was reverted. Raw measurements: [paired summary and runs](talib-cdl-risefall3methods-paired-40-2026-12-03/summary.json).

## Artifacts

- Baseline wheel SHA-256: `78E3E0240310E476C8D32B63CBF268B2149398324CEA079E8731A16A0081C9CD`
- Rejected candidate wheel SHA-256: `628F08C67D14696EB9040232C8800DEF668A3F94B5A66BCA02610187BA06FE88`
