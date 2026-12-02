# Amihud panel benchmark (2026-11-28)

## Workload

- Rust release build on Windows x86_64.
- 1,000 trading rows × 50 symbols.
- Both built-in outputs (`ILLIQ_21D`, `ILLIQ_252D`) evaluated in one panel sweep.
- Inputs: close and dollar volume; returns are derived once per panel.
- Criterion: 10 samples, 1 second measurement and 1 second warm-up.

## Result

- Sweep latency: **853.72 µs** midpoint; 95% interval **785.88–934.21 µs**.
- Throughput: **117.13 million output cells/s** midpoint; interval
  **107.04–127.25 million cells/s**.
- One high mild outlier was reported among 10 samples.

This is a local capacity baseline for the new formula library. It is not a
TA-Lib comparison: Amihud illiquidity has no same-semantics TA-Lib indicator.
Repeat with the command below when comparing future implementations:

```powershell
cargo bench -p qx-finkit --bench factor_library_bench -- factor_library_amihud_panel --sample-size 10 --measurement-time 1 --warm-up-time 1
```
