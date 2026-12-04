# SuperTrend direct-close-read trial — rejected (2026-12-04)

The candidate removed temporary AVX2 spills for current and previous close,
reading those values directly from the input inside the ordered trend
recurrence. True-range and midpoint calculations, recurrence order, and
floating-point expressions were unchanged.

## Verification

- Linux x86_64 / Fedora 44 under WSL2, AMD Ryzen 7 8700G.
- Installed-wheel `SUPERTREND` benchmark, 40 alternating paired rounds at
  1K, 100K, and 1M rows.
- 0 API errors and 0 numeric/NaN-mask parity failures.
- Candidate wheel SHA-256:
  `41b69cc80e34f55d6a01ccfd227043f934c8e5004b97d64d6801fde8ebdaecc1`.

| Rows | Baseline median | Candidate median | Candidate improvement | Candidate faster rounds | Candidate vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 3.406 us | 3.346 us | 1.77% | 29/40 | 0.706x |
| 100,000 | 243.967 us | 241.247 us | 1.12% | 27/40 | 0.796x |
| 1,000,000 | 3,073.857 us | 3,049.373 us | 0.80% | 24/40 | 0.764x |

Although all three candidate medians were lower, the change was below 2% at
every size and the 1M result won only 24/40 rounds. The improvement was not
stable enough to keep; the original AVX2 close loads and stack lanes were
restored. The candidate remained slower than TA-Lib at every size. Raw data
are in [`summary.json`](talib-supertrend-close-direct-paired-40-2026-12-04/summary.json).
