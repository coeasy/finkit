# OBV ordered-delta AVX2 candidate (2026-11-28)

This five-round candidate vectorized delta calculation while retaining the original accumulation order. It was rejected: at 1M rows its median TA-Lib/Finkit ratio was 0.993× and only 1/5 rounds were faster. Reference parity passed; the fused scalar implementation remains enabled.

Raw rounds: [r1](r1.json), [r2](r2.json), [r3](r3.json), [r4](r4.json), [r5](r5.json).
