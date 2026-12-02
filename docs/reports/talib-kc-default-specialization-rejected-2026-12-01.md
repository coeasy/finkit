# KC default-parameter specialization — rejected

Date: 2026-12-01

## Experiment

The common `(timeperiod=20, atrperiod=10, nbdev=2.0)` KC call was dispatched
to a const-generic instantiation. All other parameters used the generic
kernel. The baseline was the same finite-input validation fusion without
specialization. Installed abi3 wheels were measured in 20 alternating paired
rounds on Linux x86_64, with TA-Lib 0.8.1 parity checked on every call.

## Result

| Rows | Baseline median | Candidate median | Latency change | Candidate faster rounds | Candidate / TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 5.926 us | 5.913 us | 0.5% slower | 8/20 | 0.671x |
| 100,000 | 787.777 us | 827.413 us | 1.7% slower | 7/20 | 1.425x |
| 1,000,000 | 10,013.476 us | 10,269.381 us | 0.7% slower | 10/20 | 1.291x |

API errors: 0. TA-Lib parity failures: 0. Results were flat or regressed and
did not show a stable gain, so the const-generic dispatch was removed.

Raw paired measurements: [paired benchmark directory](talib-kc-default-specialization-paired-20-2026-12-01/).
