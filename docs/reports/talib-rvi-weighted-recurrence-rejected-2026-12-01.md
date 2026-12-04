# RVI weighted-window recurrence trial (rejected)

Date: 2026-12-01. The trial updated each four-bar weighted average by its
entering and leaving values, with direct recalculation every 64 bars and on
non-finite windows.

20 paired rounds against the prior implementation:

| Rows | Prior median | Trial median | Latency change | Trial faster |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 5.576 us | 5.650 us | 1.4% slower | 8/20 |
| 100,000 | 496.541 us | 496.457 us | 0.0% faster | 9/20 |
| 1,000,000 | 5,832.370 us | 5,758.807 us | 1.6% faster | 11/20 |

Numeric parity: 0 failures. The long-input gain was not stable or large enough
to justify the recurrence, and the short case regressed; the code was reverted.
