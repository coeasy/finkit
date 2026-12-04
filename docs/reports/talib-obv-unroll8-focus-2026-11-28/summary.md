# OBV eight-step unroll candidate (2026-11-28)

Windows 11 x64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1. Each JSON file is one fresh process and measures the installed release wheel at 1M rows. All ten outputs match TA-Lib; there were no API errors or parity failures.

| Path | Median TA-Lib / Finkit | Faster rounds | Median Finkit latency |
|---|---:|---:|---:|
| Existing four-step scalar loop, prior ten-process baseline | 1.00731273× | 7/10 | 1,255.643 µs |
| Candidate eight-step scalar loop | 1.00325250× | 5/10 | 1,266.018 µs |

The candidate range was 0.97954728×–1.11297526×. The runs were separate, not interleaved; the candidate's median ratio and Finkit latency both regressed against the recorded baseline. The eight-step loop was rejected and removed. The four-step scalar loop remains the current implementation. Raw candidate measurements are in `r1.json` through `r10.json`.
