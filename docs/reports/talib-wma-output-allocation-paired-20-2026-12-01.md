# WMA result-allocation path: matched-binary paired benchmark

Date: 2026-12-01<br>
Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1.

The public `wma(..., out=None)` path previously allocated a NumPy array in
Python and then called the Rust `_fast_wma_into` entry point. It now calls the
existing Rust `_fast_wma` entry point, which allocates and returns the NumPy
result in one native call. The explicit `out=` path is unchanged.

The baseline and candidate used the same Finkit extension binary (SHA-256
`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`). The
four input lengths were measured in 20 alternating paired rounds. There were
**0 API errors and 0 parity failures**.

| Rows | Old path median | Candidate median | Latency reduction | Candidate faster than TA-Lib |
|---:|---:|---:|---:|---:|
| 1,000 | 1.802 µs | 1.511 µs | 16.2% | 1.0091× |
| 10,000 | 8.436 µs | 8.217 µs | 2.6% | 1.5517× |
| 100,000 | 76.916 µs | 75.662 µs | 1.4% | 1.6636× |
| 1,000,000 | 1,328.713 µs | 1,309.117 µs | 1.9% | 1.3113× |

All 20 paired rounds had lower candidate latency at 1K and 10K; 17/20 at 100K
and 13/20 at 1M. WMA now clears the measured TA-Lib median at all four sizes,
with a narrow 0.9% margin at 1K. The full strict release gates still need to
be rerun after all remaining optimizations.

Machine-readable results:
[`summary.json`](talib-wma-output-allocation-paired-20-2026-12-01/summary.json).
