# CDLEVENINGSTAR condition-order trial — rejected (2026-12-04)

The candidate moved the three rolling-body threshold checks ahead of the
price-action checks in the finite-input loop. It preserved API behavior and
the TA-Lib numeric/NaN-mask contract, with zero errors or parity failures in
the 40-round comparison.

It made every tested size materially slower, so the condition order has been
restored to the original short-circuit order.

| Rows | Baseline median | Candidate median | Paired latency reduction | Candidate faster rounds | Candidate speedup vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1.940 us | 2.305 us | -19.24% | 0/40 | 0.851× |
| 100,000 | 162.468 us | 199.743 us | -23.49% | 0/40 | 0.825× |
| 1,000,000 | 1,802.468 us | 2,187.015 us | -21.27% | 2/40 | 0.763× |

Raw rounds and environment details are in
[`summary.json`](eveningstar-condition-order-paired-40-2026-12-04/summary.json).
