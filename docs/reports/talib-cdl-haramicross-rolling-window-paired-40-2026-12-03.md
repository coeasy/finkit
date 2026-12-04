# CDLHARAMICROSS fixed rolling-window optimization

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change

The kernel now seeds the 10 true-range values once and uses a fixed-size ring for steady-state updates. Each step still subtracts the oldest value before adding the current true range, preserving the previous floating-point accumulation order and TA-Lib candle classification behavior. The generic warm-up count and average branches are removed from the hot loop.

The baseline wheel contains the already accepted CDLTRISTAR optimization and differs from the candidate only by this CDLHARAMICROSS change.

## Results

The public `CDLHARAMICROSS` API was measured at 1K, 10K, 100K and 1M rows. Each pair uses the same benchmark environment and alternates execution order. The paired latency reduction is the median of `1 - candidate / baseline` for each paired round.

| Rows | Baseline median (µs) | Candidate median (µs) | Paired reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 3.481 | 2.955 | 15.27% | 39/40 | 0.952× |
| 10K | 31.453 | 26.571 | 15.59% | 39/40 | 0.971× |
| 100K | 315.996 | 266.341 | 15.72% | 39/40 | 0.992× |
| 1M | 3340.625 | 2878.942 | 13.92% | 39/40 | 0.926× |

Across all 160 public API observations there were **0 API errors and 0 parity failures**. The candidate is consistently faster than its Finkit baseline, but remains slower than TA-Lib at all four lengths. Keep the optimization as a measured improvement; it does not satisfy the strict TA-Lib release gate. The full 603-case and 160-case gates must be rerun on the combined final wheel.

## Artifacts

- Baseline wheel SHA-256: `82A32FFFD63EB4DD7E445EE4CE7626F197BFDAC7BB423C611D45864879B1BC1E`
- Candidate wheel SHA-256: `9EF94C889FEA8B6F3E43431AD0F8D24CE5525E0FD4B07B30ABD435DAA4CAC3A7`
- Per-round machine data: [paired summary and raw runs](talib-cdl-haramicross-paired-40-2026-12-03/summary.json)
