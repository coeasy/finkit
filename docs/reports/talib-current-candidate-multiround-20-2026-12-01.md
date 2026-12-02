# 当前候选 TA-Lib 20 轮性能复核 — 2026-12-01

## 结论

严格逐案例门禁未通过，不能据此发布 v0.7.0。两组比较均为 0 API 错误、0 parity 失败，但仍有慢于 TA-Lib 的案例；几何平均加速大于 1×不能代替逐案例通过。

| 门禁组 | 每轮案例 | 20 轮观测 | 中位案例慢项 | 几何平均加速 |
|---|---:|---:|---:|---:|
| 公式/核心：32 个指标 + 8 条代表公式 × 4 个长度 | 160 | 3,200 | 47/160 | 1.2367× |
| 全部公开 TA-Lib 重叠：201 个 API × 3 个长度 | 603 | 12,060 | 194/603 | 1.3814× |

全量重叠组按 1K / 100K / 1M 行分别有 87 / 45 / 62 个慢项。完整逐案例中位数、快于基准的轮数和耗时见[全量摘要](talib-current-candidate-multiround-20-2026-12-01/all-current-public-overlap/summary.md)及[全量 JSON](talib-current-candidate-multiround-20-2026-12-01/all-current-public-overlap/summary.json)。公式/核心慢项见[核心摘要](talib-current-candidate-multiround-20-2026-12-01/release-formula-core/summary.md)及[核心 JSON](talib-current-candidate-multiround-20-2026-12-01/release-formula-core/summary.json)。

全量组最慢案例包括 `SUPERTREND@1K`（0.48×）、`ERI@1M`（0.50×）、`SMI@1M`（0.50×）、`MINMAX@1M`（0.52×）、`RMA@1K`（0.52×）和 `AC@1K`（0.54×）。公式/核心组主要瓶颈为 ATR14（公式与指标路径各长度都慢，约 0.58–0.66×）、KAMA20（公式与指标路径）、MACD、ADOSC、DEMA20 和 SAR。

## 环境与解释

- Linux x86_64 / glibc 2.36，Python 3.13.18，NumPy 2.5.3，Finkit 0.7.0，TA-Lib Python/Core 0.8.1。
- 安装版 wheel 从候选工作区构建；源码基线提交为 `39de929711e5551ae99ded8d986eeff3d4ff73a3`，测量时工作区含未提交的性能改动。
- 对照仅适用于 TA-Lib 有同语义入口的 API。Alpha158/360 特征矩阵和 GTJA 复合因子没有可直接等同的 TA-Lib 整库对照，应使用独立参考值、吞吐和内存基准。
- 两组 parity/API 错误均为 0。公式/核心组有 47 个慢案例；全部公开重叠组有 194 个慢案例，因此严格“全部快于 TA-Lib”条件没有通过。
