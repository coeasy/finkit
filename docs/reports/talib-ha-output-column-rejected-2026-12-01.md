# HA direct-output recurrence candidate — rejected

Date: 2026-12-01

## Experiment

The AVX2 Heikin-Ashi kernel wrote each four-row `HA_Open` recurrence result
directly into its output column, then reloaded that column for vector high/low
calculation. This removed a four-element stack buffer and its vector store/load.
The comparison used the same release source before and after this isolated
change, installed abi3 wheels, Linux x86_64, and 20 alternating paired rounds.

## Result

| Rows | Baseline median | Candidate median | Latency change | Candidate faster rounds | Candidate / TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.162 us | 2.810 us | 29.4% slower | 2/20 | 0.773x |
| 100,000 | 671.771 us | 747.408 us | 9.3% slower | 7/20 | 0.997x |
| 1,000,000 | 7,553.721 us | 8,080.575 us | 7.2% slower | 4/20 | 0.547x |

API errors: 0. Numeric parity failures: 0. The candidate was reverted because it
regressed all three sizes. The stack-buffer implementation remains in source.

Raw per-round data: [paired benchmark directory](talib-ha-output-column-paired-20-2026-12-01/).
