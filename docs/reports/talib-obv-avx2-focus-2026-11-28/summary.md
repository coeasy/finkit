# OBV AVX2 prefix candidate (2026-11-28)

This five-round large-input candidate was rejected. The 1M-row median TA-Lib/Finkit speed ratio was 0.841×, so the candidate was materially slower despite matching the reference output within the report tolerance. The fused scalar OBV path remains in use.

Raw rounds: [r1](r1.json), [r2](r2.json), [r3](r3.json), [r4](r4.json), [r5](r5.json).
