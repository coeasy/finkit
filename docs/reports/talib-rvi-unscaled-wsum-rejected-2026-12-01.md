# RVI unscaled weighted-sum candidate rejected — 2026-12-01

The candidate replaced two per-bar `wavg4` recalculations with unscaled weighted sums updated through a four-value ring, with direct reseeding every 64 bars and when non-finite values appeared.

| Input length | Baseline median | Candidate median | Candidate faster rounds | Candidate / TA-Lib |
|---:|---:|---:|---:|---:|
| 1,000 | 5.733 µs | 5.794 µs | 10/20 | 0.631× |
| 10,000 | 52.684 µs | 55.089 µs | 6/20 | 0.648× |
| 100,000 | 529.584 µs | 549.747 µs | 9/20 | 0.672× |
| 1,000,000 | 6,550.877 µs | 6,594.564 µs | 9/20 | 0.624× |

There were 0 API errors and 0 parity failures, but the candidate was slower at all four median sizes, so it was reverted. This differs from the earlier rejected recurrence trial by tracking unscaled weighted sums and raw deltas; neither approach justified replacing the direct `wavg4` kernel. Per-round measurements are in the paired directory.
