# CDLEVENINGSTAR body-ring optimization (accepted, 2026-12-04)

The finite-input path now keeps the previous twelve candle-body lengths in a
16-slot stack ring. This removes the full-length body vector and its separate
finite-value scan. If an open/close body is non-finite, the implementation
recomputes through the reference path, preserving the existing behavior.

The 257-row Rust regression test covers multiple ring wraps, a midstream NaN,
and an infinite close. It passed. A 40-round alternating installed-wheel
comparison against the pre-change source build reported zero API errors and
zero numeric or NaN-mask parity failures.

| Rows | Baseline median | Candidate median | Paired latency reduction | Candidate faster rounds | Speedup vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1.964 us | 1.932 us | 2.09% | 34/40 | 1.008× |
| 100,000 | 165.024 us | 162.887 us | 1.51% | 27/40 | 1.024× |
| 1,000,000 | 2,301.215 us | 1,802.104 us | 21.88% | 40/40 | 0.931× |

The change is retained: every size improved against the matched Finkit
baseline, and the 1M-row gain was stable in all 40 pairs. The 1M case remains
slower than TA-Lib, so this optimization does not pass the strict release
gate.

Candidate wheel SHA-256:
`a24f14c31fb134721b6bef0a66b70b60df797074f8bf86b4f3342ba1850e9aae`.
Raw paired results are in
[`cdleveningstar-body-ring-paired-40-2026-12-04.json`](cdleveningstar-body-ring-paired-40-2026-12-04.json).
