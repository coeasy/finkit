# Heikin–Ashi scalar-only threshold trial — rejected (2026-12-04)

The candidate disabled the AVX2 chunk path for the three release-gate sizes
(1K, 100K, and 1M rows). Both wheels were built from the same working tree;
only the dispatch threshold differed. The trial checks whether avoiding the
per-chunk AVX2 validation and temporary lane handling improves the long path.

## Verification

- Linux x86_64 / Fedora 44 under WSL2, AMD Ryzen 7 8700G.
- Installed-wheel Python benchmark, 40 alternating paired rounds.
- Public `HA` API: 0 API errors and 0 numeric/NaN-mask parity failures.
- Candidate wheel SHA-256:
  `9434bd565adb0fab3e47f1142cbef9e9c1c2b386e03d87007a5bad8671141fc9`.

| Rows | AVX2 baseline median | Scalar candidate median | Candidate latency change | Candidate faster rounds | Candidate vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.158 us | 3.049 us | 41.29% slower | 0/40 | 0.700x |
| 100,000 | 634.465 us | 693.238 us | 9.26% slower | 5/40 | 0.940x |
| 1,000,000 | 7,037.096 us | 7,665.082 us | 8.92% slower | 6/40 | 0.539x |

The scalar-only candidate lost at every size and was rejected. The AVX2
dispatch threshold remains 1,000 rows. Raw paired results are in
[`summary.json`](talib-ha-scalar-only-paired-40-2026-12-04/summary.json).
