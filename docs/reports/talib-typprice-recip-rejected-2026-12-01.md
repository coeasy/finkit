# TYPPRICE AVX2 reciprocal-multiply trial (rejected) — 2026-12-01

## Scope

Replace the AVX2 vector division by constant `3.0` with multiplication by the precomputed reciprocal `1.0 / 3.0`. The scalar tail and API remained unchanged. The candidate was built from the current v0.7.0 worktree and compared with the immediately preceding wheel using 20 paired rounds.

## Results

| Input rows | Baseline median (µs) | Candidate median (µs) | Median latency reduction | Candidate faster rounds | Candidate vs TA-Lib |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.7988 | 0.7507 | 6.38% | 18/20 | 1.0924× |
| 100,000 | 32.1211 | 31.1691 | 6.15% | 12/20 | 1.7633× |
| 1,000,000 | 1,345.3935 | 1,298.2175 | 3.14% | 12/20 | 0.9069× |

The paired run reported zero API errors and zero parity failures. Nevertheless, the 100K and 1M improvements were not stable (only 12/20 wins), and the candidate remained slower than TA-Lib at 1M. The median gains are too small to distinguish reliably from run-to-run noise at the two larger sizes.

## Decision

Rejected and reverted. Keep the existing AVX2 division to preserve a stable, evidence-backed baseline. This change does not move the strict all-comparable-cases TA-Lib release gate to passing.

## Raw artifacts

- `typprice-reciprocal-2026-12-01/summary.json`
- `typprice-reciprocal-2026-12-01/baseline/`
- `typprice-reciprocal-2026-12-01/candidate/`
