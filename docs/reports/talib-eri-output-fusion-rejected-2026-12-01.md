# ERI output-loop fusion trial (rejected)

Date: 2026-12-01. The trial merged Force Index, Bull Power and Bear Power
output generation into one pass after EMA calculation.

20 paired rounds against the prior implementation:

| Rows | Prior median | Trial median | Latency change | Trial faster |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.455 us | 2.470 us | 0.3% slower | 8/20 |
| 100,000 | 299.381 us | 333.894 us | 12.0% slower | 1/20 |
| 1,000,000 | 5,020.143 us | 5,250.696 us | 4.3% slower | 6/20 |

Numeric parity: 0 failures. The fused loop did not improve throughput and was
reverted. The existing separate output loops remain in the source.
