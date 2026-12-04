# ATR FMA 递推优化复测 — 2026-11-30

## 方法

对 `atr_into` 的 Wilder 递推增加运行时 FMA 快路；True Range 计算与样本顺序保持不变，未引入临时数组。基线与候选 wheel 在同一 Linux x86_64 / glibc 2.36 环境交替运行，各 20 轮，周期为 14。验证集合含 1K、100K、1M 行；每组 60 个观测、0 API 错误、0 TA-Lib parity 失败。

## 结果

| 行数 | 标量版耗时 | FMA 耗时 | Finkit 耗时下降 | TA-Lib / FMA Finkit |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.439 µs | 2.052 µs | 15.9% | 0.588× |
| 100,000 | 187.66 µs | 146.82 µs | 21.8% | 0.581× |
| 1,000,000 | 1,989.24 µs | 1,573.79 µs | 20.9% | 0.695× |

虽然明显缩短了 Finkit 的运行时间，ATR 仍未达到 TA-Lib 的速度。此前单独 AVX2 向量化 True Range 的同机 20 轮对照没有稳定收益，已撤回：100K 标量/AVX2 中位耗时为 187.58/187.41 µs，1M 为 1,993.44/2,003.27 µs；0 parity/API 错误。结果见[AVX2 基线](talib-atr-scalar-baseline-2026-11-30.json)和[AVX2 候选](talib-atr-avx2-candidate-2026-11-30.json)。这说明瓶颈主要在递推。

机器数据：[标量基线 20 轮](talib-atr-fma-scalar-baseline-2026-11-30.json) · [FMA 候选 20 轮](talib-atr-fma-candidate-2026-11-30.json)。非 FMA CPU 使用原标量路径；其他平台性能尚未测量。
