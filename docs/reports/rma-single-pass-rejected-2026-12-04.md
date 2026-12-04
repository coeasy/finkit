# RMA fused finite-check trial — benchmark invalidated (2026-12-04)

The experiment changed the formula helper `math::moving_avg::rma` to check
non-finite values while emitting output, and that source edit has since been
removed. The paired benchmark used the public Python `RMA` API, whose call path
dispatches to `indicators::talib_ext::rma_profile`; it does not call the edited
formula helper.

The targeted helper test verified the helper's NaN behavior, but it did not
validate the public `RMA` implementation. The 40-round public-API timings below
therefore did not exercise the code under test. Their API/parity results only
describe the separate public path, and the timing differences are environment
variation. They cannot be attributed to this trial and must not be used to
accept or reject an RMA optimization.

| Rows | Public baseline median | Public candidate median | API/parity errors |
| ---: | ---: | ---: | ---: |
| 1,000 | 1.440 us | 1.430 us | 0 |
| 100,000 | 85.452 us | 85.271 us | 0 |
| 1,000,000 | 896.332 us | 899.525 us | 0 |

Raw rounds are retained for audit in
[`summary.json`](rma-single-pass-paired-40-2026-12-04/summary.json), but are
invalid as causal performance evidence. Any future RMA optimization must target
the implementation reached by the public call path (or benchmark the formula
helper directly) and verify that the measured binary contains that change.
