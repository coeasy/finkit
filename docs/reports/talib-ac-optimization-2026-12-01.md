# AC kernel optimization — 2026-12-01

## Result

The default `AC(5, 34, 5)` path now passes the focused TA-Lib performance check on Linux x86_64. The implementation keeps one rolling ring of median prices instead of recomputing each outgoing midpoint, then dispatches the common default periods to a compile-time-specialized kernel.

The 20-round alternating paired benchmark compared the specialized candidate with the single-ring candidate and checked each result against TA-Lib. The candidate was faster in all 20 rounds at each size, with zero API errors and zero parity failures.

| Input length | Single-ring median | Specialized median | Latency reduction | Candidate / TA-Lib | Faster rounds |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 4.133 µs | 2.891 µs | 30.8% | 1.074× | 20/20 |
| 100,000 | 326.364 µs | 191.128 µs | 41.4% | 1.556× | 20/20 |
| 1,000,000 | 3,853.963 µs | 2,442.994 µs | 36.4% | 1.274× | 20/20 |

The paired run is in [the 20-round summary](talib-ac-specialized-2026-12-01/summary.json). The prior single-ring optimization reduced latency by 29–35% relative to the pre-change implementation but remained slower than TA-Lib; its raw results are in [the single-ring summary](talib-ac-ring-candidate-2026-12-01/summary.json).

## Rejected experiment

A second design used a doubled median ring to remove two cursor-wrap checks. It was slower than the single-ring version at all three sizes and won only 8–9 of 20 rounds, so it was reverted. See [the doubled-ring summary](talib-ac-ring-v2-2026-12-01/summary.json).

## Verification boundary

- A release abi3 wheel was built from the candidate worktree and installed into an isolated site directory; the benchmark did not overwrite the baseline installation.
- The Rust `ac_fused_kernel_matches_materialized_composition` unit test passes, including `fast > slow` and heap-backed median/signal rings.
- These measurements cover the default `5/34/5` parameters on this Linux x86_64 environment. Other AC period combinations use the generic path.
- The full 603-case TA-Lib gate has not been rerun after this change. The latest complete gate before the AC optimization had 194/603 slow cases and 47/160 slow formula/core cases; those counts are not a result for the current worktree.
