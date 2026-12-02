# 逐元素算术 SIMD 五轮配对复测

环境：Windows 11 x86_64、Python 3.13.13、NumPy 2.5.3、TA-Lib Python/C 0.8.1。比较 matching-low 阈值 wheel 与当前 binary-SIMD wheel；五轮按 baseline → candidate 交替安装并运行相同公开 Python API。每轮覆盖 ADD、SUB、MULT 在 1K、100K、1M 三种长度，共 45 个观测/版本。下表为 Finkit 延迟的五轮中位数，速度比为 baseline 中位延迟 / candidate 中位延迟。

| 函数 | 长度 | Baseline µs | Candidate µs | Candidate 相对速度 |
|---|---:|---:|---:|---:|
| ADD | 1K | 0.745 | 0.722 | 1.033× |
| ADD | 100K | 25.726 | 21.918 | 1.174× |
| ADD | 1M | 2,031.347 | 1,991.013 | 1.020× |
| MULT | 1K | 0.651 | 0.644 | 1.011× |
| MULT | 100K | 24.523 | 21.716 | 1.129× |
| MULT | 1M | 1,996.014 | 1,787.753 | 1.116× |
| SUB | 1K | 0.641 | 0.653 | 0.982× |
| SUB | 100K | 24.520 | 22.436 | 1.093× |
| SUB | 1M | 1,897.253 | 1,842.681 | 1.030× |

45 个观测均 API 成功、结果 parity 通过。SIMD 候选对中大型输入有稳定的中位数收益，但短输入没有稳定提升；并且三种算术 API 在 1K 时仍慢于 TA-Lib。该改动不满足逐项全规模性能门槛，不能作为“已全面快于 TA-Lib”的证据。各轮原始 JSON：`binary-simd-{baseline,candidate}-r{1..5}-2026-11-28.json`。
