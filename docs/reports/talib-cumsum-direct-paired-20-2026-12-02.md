# CUMSUM native-call fast path: matched-binary paired benchmark

Date: 2026-12-02<br>
Environment: Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib Python/C 0.8.1.

The native CUMSUM binding already returns a NumPy array. The package facade
was still routing each result through the legacy list-to-array converter. The
public `finkit.cumsum` name now references the native callable directly. Both
packages used the same Finkit extension binary (SHA-256
`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`).

The 1K/100K/1M cases were measured in 20 alternating paired rounds. There
were **0 API errors and 0 parity failures**.

| Rows | Old path | Candidate | Latency reduction | Faster than TA-Lib | Faster rounds vs old path |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 1.008 µs | 0.830 µs | 17.2% | 1.0242× | 19/20 |
| 100,000 | 45.440 µs | 45.410 µs | 0.8% | 1.3987× | 13/20 |
| 1,000,000 | 1,122.123 µs | 1,134.827 µs | -0.8% | 1.1671× | 8/20 |

CUMSUM now clears the TA-Lib median at every tested size. The 1K call, which
was a strict-gate slow case, is 2.4% faster than TA-Lib after removing the
package result-conversion wrapper. Large-input variation was under 1% versus
the prior path and remained faster than TA-Lib.

Machine-readable results:
[`summary.json`](talib-cumsum-direct-paired-20-2026-12-02/summary.json).
