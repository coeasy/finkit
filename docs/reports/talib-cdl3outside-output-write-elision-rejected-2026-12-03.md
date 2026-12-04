# CDL3OUTSIDE output-write elision trial — rejected

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Trial

The public output-producing path was changed to rely on its zero-initialized `Array1` and write only nonzero classifications. The caller-owned `cdl_3outside_into` path kept its contract of clearing the supplied output before use. The targeted unit test and full TA-Lib golden comparison passed.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Paired reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 1.122 | 1.060 | 5.18% | 38/40 | 0.898× |
| 10K | 7.974 | 8.003 | -1.99% | 23/40 | 0.834× |
| 100K | 78.191 | 79.427 | -1.82% | 12/40 | 0.821× |
| 1M | 894.676 | 1035.572 | -14.21% | 1/40 | 0.721× |

There were **0 API errors and 0 parity failures**, but the long-input path regressed significantly and the mid-sized inputs did not improve reliably. The change was reverted. Raw measurements: [paired summary and runs](talib-cdl3outside-output-write-elision-paired-40-2026-12-03/summary.json).

## Artifacts

- Baseline wheel SHA-256: `78E3E0240310E476C8D32B63CBF268B2149398324CEA079E8731A16A0081C9CD`
- Rejected candidate wheel SHA-256: `9D279E11DB8C400E75C87937198A0A81D4079668A7DD68542A9D1F4705F1F5A2`
