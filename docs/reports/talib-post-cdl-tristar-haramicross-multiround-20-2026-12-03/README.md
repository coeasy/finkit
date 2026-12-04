# TA-Lib gate rerun status — 2026-12-03

This directory records a rerun against the combined wheel containing the accepted CDLTRISTAR and CDLHARAMICROSS changes. Its public API partial diagnostic predates the later CDLIDENTICAL3CROWS, CDLTAKURI and CDLHARAMI optimizations and is not a measurement of the latest source.

## Completed: formula/core gate

- 20 rounds × 160 cases = 3,200 observations.
- 0 API errors and 0 parity failures.
- Geometric mean of per-case median speedups: 1.315021×.
- 25 strict cases remain at or below TA-Lib speed.
- Full summary: [formula/core report](release-formula-core/summary.md).

## Partial diagnostic: public API overlap

The public API gate contains 201 APIs × 3 sizes = 603 cases per round. Its first two rounds completed and are retained as `all-current-public-overlap/r1.json` and `r2.json`. The remaining 18 rounds were intentionally deferred until the current optimization work stabilizes, because one round takes several minutes and another accepted code change would invalidate a full intermediate 20-round release gate. These two rounds are not a strict release result and must not be reported as a passed or completed gate.

Both rounds recorded 0 API errors and 0 parity failures. The final public API 20-round gate is still required.

## Candidate artifact

Wheel SHA-256: `9EF94C889FEA8B6F3E43431AD0F8D24CE5525E0FD4B07B30ABD435DAA4CAC3A7`.
