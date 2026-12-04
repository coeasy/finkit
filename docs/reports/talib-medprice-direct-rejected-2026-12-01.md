# MEDPRICE direct NumPy ownership trial rejected (2026-12-01)

The generated Python binding was changed temporarily to allocate an uninitialized `MaybeUninit<f64>` buffer, fill it through `medprice_into`, and transfer ownership directly into a NumPy array. The generator was also taught to classify that return as NumPy-direct.

A paired 20-round benchmark on Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib 0.8.1 compared the candidate against the accepted ATR-SIMD baseline. MEDPRICE median latency changed by -0.03% at 1K (10/20 candidate wins), -1.50% at 100K (9/20 wins), and -3.52% at 1M (6/20 wins). The public call was 0.637x / 1.210x / 1.078x TA-Lib at those sizes. API errors: 0; parity failures: 0.

Decision: reject and revert the binding/generator changes. The direct ownership path adds unsafe code without a stable improvement. Raw paired observations are in `talib-medprice-direct-paired-20-2026-12-01/summary.json`.
