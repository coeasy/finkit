# HA AVX2 combined input-validity check — rejected (2026-12-04)

The candidate replaced four repeated per-vector finite/nonzero checks with a
combined lane check for the four OHLC vectors. Exceptional and zero-valued
lanes still fell back to the existing scalar path. The candidate was paired
against a wheel built from the same Windows worktree with only this change
reverted.

## Verification

- Release Rust tests: 8 Heikin-Ashi unit tests passed; 2 classic-pattern
  integration assertions and 1 TA-Lib golden passed.
- Paired Python benchmark: 40 alternating rounds at 1K, 100K, and 1M rows.
- API errors: 0; numeric and NaN-mask parity failures: 0.
- Environment: Windows x86_64, AMD Ryzen 7 8700G, Python 3.13.13, NumPy 2.5.3,
  TA-Lib Python/C 0.8.1.
- Baseline wheel SHA-256:
  `424a35b0e26ae7219fc9e2c596736f23d62477ca2152bfb1abb40d73b156caa1`.
- Candidate wheel SHA-256:
  `721bd70adf3912077afa91f1b06519d1135c0e1c16df0f8b2a813eb135960438`.

| Rows | Baseline median | Candidate median | Candidate change vs baseline | Candidate faster rounds | Candidate speedup vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.234 us | 2.203 us | +0.97% | 27/40 | 1.339x |
| 100,000 | 791.308 us | 815.491 us | -2.75% | 13/40 | 1.039x |
| 1,000,000 | 4,653.050 us | 4,688.077 us | -1.50% | 19/40 | 1.077x |

The small-input improvement was marginal, while both larger inputs regressed
and neither won more than half its paired rounds. The candidate was reverted.
The Windows TA-Lib comparison is diagnostic and does not replace the Linux
strict release gate. Raw rounds are in
[`summary.json`](ha-avx2-bitmask-paired-40-2026-12-04/summary.json).
