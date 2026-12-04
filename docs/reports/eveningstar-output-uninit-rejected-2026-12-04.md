# CDLEVENINGSTAR output pre-zeroing removal — rejected (2026-12-04)

The experiment replaced zero-initialized output allocation with an uninitialized
`i32` buffer that the rolling kernel writes element by element. The focused Rust
regression test passed and the wheel comparison reported zero API errors and
zero numeric or NaN-mask parity failures.

The 40-round alternating comparison used the accepted body-ring build as the
baseline. The change improved 1M rows but regressed both smaller sizes, so it
does not satisfy the per-size acceptance rule and has been reverted.

| Rows | Baseline median | Candidate median | Paired latency reduction | Candidate faster rounds | Candidate speedup vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1.948 us | 1.966 us | -1.15% | 11/40 | 0.994× |
| 100,000 | 162.895 us | 166.634 us | -2.09% | 6/40 | 1.005× |
| 1,000,000 | 1,812.770 us | 1,689.255 us | 6.53% | 36/40 | 0.990× |

Raw rounds and environment details are in
[`summary.json`](eveningstar-uninit-paired-40-2026-12-04/summary.json).
