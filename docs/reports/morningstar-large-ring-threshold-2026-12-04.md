# CDLMORNINGSTAR large-input ring threshold (2026-12-04)

The fixed 10-bar body averages use a 16-slot stack ring for inputs of at least
1,000,000 rows. Shorter inputs retain the existing materialized implementation;
the unconditional ring candidate had previously regressed 1K and 100K inputs.
The ring path falls back to the reference implementation when a body is
non-finite.

The targeted Rust test passed with multiple ring wraps and NaN/Inf fallback.
A 40-round alternating installed-wheel comparison had zero API errors and
zero numeric or NaN-mask parity failures.

| Rows | Baseline median | Candidate median | Paired latency reduction | Candidate faster rounds | Candidate speedup vs TA-Lib |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 1.655 us | 1.658 us | -0.07% | 18/40 | 1.065× |
| 100,000 | 132.916 us | 133.012 us | -0.19% | 18/40 | 1.114× |
| 1,000,000 | 1,922.458 us | 1,888.027 us | 2.10% | 31/40 | 0.785× |

The 1K/100K differences are below 0.3% and are not consistent across paired
rounds. The large path is retained for its repeatable 1M improvement; that
case still remains slower than TA-Lib. Raw rounds and environment details are
in [`summary.json`](morningstar-large-ring-threshold-paired-40-2026-12-04/summary.json).
