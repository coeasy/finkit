# KC seed-loop fusion candidate rejected (2026-12-04)

The candidate merged Keltner's EMA seed/recurrence and ATR seed into one loop
while retaining finite-value fallback and arithmetic order. It was compared
against the current installed wheel with 40 alternating paired rounds on
Windows 11 x64, Python/TA-Lib 0.8.1, at 1K, 100K, and 1M rows.

| Rows | Baseline median | Candidate median | Latency reduction | Candidate wins | Speedup vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 7.081 us | 7.256 us | -1.80% | 13/40 | 1.544x |
| 100,000 | 1,264.700 us | 1,237.276 us | 2.49% | 23/40 | 1.820x |
| 1,000,000 | 8,613.900 us | 8,392.500 us | 3.96% | 23/40 | 1.797x |

API errors: 0. TA-Lib numerical and NaN-mask parity failures: 0. The gains at
100K and 1M were too small and inconsistent to justify the change, while the
1K case regressed. The candidate was reverted. This Windows screening result
does not replace the Linux release gate.

Raw paired measurements: [benchmark directory](talib-kc-seed-fusion-windows-paired-40-2026-12-04/).
