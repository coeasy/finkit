# ZLEMA FMA recurrence and dispatch threshold

Date: 2026-12-01

## Change

The steady-state recurrence now uses an x86 FMA helper when at least 256 output rows remain and the CPU supports FMA. The fused recurrence retains the original adjusted-price expression and changes only the final multiply-add rounding; parity is checked against TA-Lib in the paired benchmark.

## Paired benchmarks

The first 20-round comparison against the warm-up-only candidate used the FMA helper at 100K and 1M rows, with a 4,096-row crossover:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.451 us | 2.450 us | 0.3% | 11/20 | 0.702x |
| 100,000 | 191.366 us | 149.827 us | 21.8% | 20/20 | 0.996x |
| 1,000,000 | 2349.302 us | 1856.312 us | 20.4% | 20/20 | 0.870x |

A second 20-round comparison lowered the crossover to 256 steady rows. At 1K the median fell from 2.451 us to 2.073 us (16.2%); the candidate was faster in 19/20 rounds, with a TA-Lib speedup of 0.821x. The 100K/1M paths are unchanged by this threshold adjustment.

Across the measured comparisons: API errors 0; numeric parity failures 0. The FMA path and 256-row crossover are retained. 100K is near parity with TA-Lib; 1K and 1M still need further optimization.

Raw paired measurements: `talib-zlema-fma-trial-2026-12-01/summary.json` and `talib-zlema-fma-crossover-trial-2026-12-01/summary.json`.
