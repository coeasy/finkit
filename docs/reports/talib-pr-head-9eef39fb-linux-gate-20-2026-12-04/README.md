# Linux installed-wheel TA-Lib gate — commit `9eef39fb`

GitHub Actions run: [TA-Lib installed-wheel release gate #596](https://github.com/coeasy/finkit/actions/runs/47280294211). The candidate wheel built successfully, passed public API/numeric contracts and the Architecture v3 gate, then failed the 20-round strict median gate. No release was created.

## Scope and result

- Public overlap: 201 same-name APIs × 1K/100K/1M = 603 cases and 12,060 paired observations. **118/603** medians were slower than TA-Lib; by input size: 52/201, 28/201, and 38/201. Geometric mean speedup: **1.554382×**.
- Core/formula: 32 formula and 128 indicator cases × 1K/10K/100K/1M = 160 cases and 3,200 paired observations. **22/160** medians were slower; by size: 11/40, 3/40, 4/40, and 4/40. Geometric mean speedup: **1.342979×**.
- Both gates reported 0 API errors, 0 numerical parity failures, and 0 NaN-mask failures.
- The strict release condition is zero slower medians in both suites. This candidate does not meet it.

The largest public slowdowns were HA@1M (0.456×), SuperTrend@1K (0.649×), MACDFIX@1M (0.688×), ERI@1M (0.696×), Keltner Channels@1K (0.721×), Vortex@1M (0.722×), SMI@1M (0.754×), Donchian@1M (0.766×), and WCLPRICE@1K (0.767×). See the full per-case medians in [public overlap](all-current-public-overlap/summary.md) and [formula/core](release-formula-core/summary.md); machine-readable summaries are alongside them.

The largest formula/core misses were ATR14 formula@1K (0.825×), ATR14 formula@1M (0.829×), KAMA20 formula@1K (0.860×), SAR indicator@1K (0.890×), KAMA20 indicator@1K (0.900×), and TEMA20 indicator@1K (0.917×).

## PERCENTRANK batch-kernel candidate

Commit `9eef39fb` processes four adjacent windows together in the finite AVX2 path. The strict Linux gate measured PERCENTRANK at 0.969×/0.979×/0.978× TA-Lib for 1K/100K/1M, so it remains a release miss. A separate 40-round alternating Windows wheel comparison against the preceding implementation measured 7.47%/8.60%/14.20% lower median latency, with 35/40, 35/40, and 39/40 candidate wins; there were 0 API errors and 0 parity failures. The source optimization is retained because it improves the prior Finkit implementation, while additional work is still needed to beat TA-Lib on the Linux release runner. See [paired measurements](talib-percentrank-avx2-batch-windows-paired-40-2026-12-04.md) and [machine data](summary.json).

## Release status

The general CI, documentation, competitive benchmark, multilang release, cross-platform, and Python wheel workflows all succeeded for this head. Only the strict TA-Lib performance gate failed. Keep the release tag blocked while any of the 763 strict cases remains slower; next priority is to fuse or reduce work in the largest shared rolling/recursive kernels, then optimize the remaining short-array and candlestick paths. Re-run the complete Linux installed-wheel gate after the candidate set is ready.
