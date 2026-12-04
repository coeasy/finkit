# Wilder RMA FMA 优化复测 — 2026-11-30

## 方法

针对 Python `RMA` 实际调用的 `rma_profile_into`，在运行时确认 CPU 支持 FMA 时使用 FMA 递推内核；其他 CPU 保留原标量实现。基线 wheel 与 FMA 候选 wheel 均在同一 Linux x86_64 / glibc 2.36 环境中安装测量，各 20 轮，周期为 30；结果按每个长度的 20 轮中位数汇总。两边都是 60 个观测、0 API 错误、0 parity 失败。

## 结果

| 长度 | 基线 Finkit | FMA Finkit | Finkit 耗时下降 | TA-Lib / FMA Finkit |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.534 µs | 2.149 µs | 15.2% | 0.515× |
| 100,000 | 185.90 µs | 145.79 µs | 21.6% | 0.574× |
| 1,000,000 | 1,945.79 µs | 1,532.63 µs | 21.2% | 0.603× |

三种长度速度比几何平均从 0.4552× 提升到 0.5628×。这是可复现的内核优化，但 RMA 仍慢于 TA-Lib，不能计作该案例过门。

机器结果：[FMA 候选](talib-rma-fma-candidate-2026-11-30.json) · [标量基线](talib-rma-scalar-baseline-2026-11-30.json)。单测筛选 34 项通过。该测量针对 Linux x86_64；其他架构会走标量 fallback，尚无相同平台的性能数据。
