# PERCENTRANK four-output AVX2 batching — paired wheel benchmark

Compared the 0.7.0 Windows ABI3 wheel at commit `9eef39fb` with the preceding installed Finkit wheel. Both were measured in alternating order for 40 rounds using Python 3.13, NumPy 2.3.3, and TA-Lib Python/C 0.8.1. The same TA-Lib 0.8.1 and NumPy installation was shared by both Finkit environments.

| Rows | Previous Finkit median | Candidate median | Lower latency | Candidate faster |
|---:|---:|---:|---:|---:|
| 1,000 | 11.194 μs | 10.509 μs | 7.47% | 35/40 |
| 100,000 | 1,225.556 μs | 1,123.263 μs | 8.60% | 35/40 |
| 1,000,000 | 14,108.700 μs | 12,304.750 μs | 14.20% | 39/40 |

All 120 paired cases had 0 API errors and 0 parity failures. Candidate-to-TA-Lib median speedups on this Windows host were 2.689×, 2.723×, and 2.588×; those values are platform-specific and do not replace the Linux release gate, where the same candidate remains slightly slower than TA-Lib.

The candidate is retained as a measured improvement over the previous Finkit code. It does not satisfy the project release condition by itself.
