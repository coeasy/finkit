# HMA 兼容绑定改走 indicator 实现的候选拒绝（2026-12-04）

## 候选

将 Python 兼容绑定从 `moving_avg::hma` 临时切换到另一套已有的 `indicators::hma` 融合实现；默认周期为 20，输出形状和 warm-up 保持一致。

## 40 轮配对结果

环境：Windows 安装 wheel，TA-Lib Python/C 0.8.1，默认 HMA 参数。

| 行数 | 基线中位数 | 候选中位数 | 配对延迟收益 | 候选更快轮数 | API/parity 失败 |
|---:|---:|---:|---:|---:|---:|
| 1K | 3.203 μs | 4.234 μs | -32.04% | 0/40 | 0/0 |
| 100K | 270.19 μs | 353.72 μs | -30.87% | 0/40 | 0/0 |
| 1M | 3,553.54 μs | 4,673.92 μs | -31.69% | 0/40 | 0/0 |

候选三档均稳定退化，已撤回绑定改动，恢复 `moving_avg::hma`。HMA 仍有 Linux 严格门慢项；本次 Windows 路由试验不改变该结论。

原始逐轮结果：[summary.json](talib-hma-indicator-route-windows-paired-40-2026-12-04/summary.json)。
