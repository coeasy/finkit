# 当前候选 TA-Lib 全量复核

日期：2026-12-01。候选 wheel 由当前工作区源码以 Linux x86_64 release 配置构建，包含已接纳的优化，并已撤回 ADOSC AVX2 全有效分支试验。运行环境、逐轮输入和完整案例见链接的原始门禁报告。

## 严格门禁结果

| 范围 | 案例 | 配对观测 | 中位数慢于 TA-Lib | 按规模慢项 | 几何平均 | API 错误 / parity 失败 |
|---|---:|---:|---|---|---:|---:|
| 公式/核心 | 160 | 3,200 | 41 | 1K: 19；10K: 8；100K: 7；1M: 7 | 1.258563× | 0 / 0 |
| 全部 201 个重叠公开 API | 603 | 12,060 | 175 | 1K: 81；100K: 38；1M: 56 | 1.415053× | 0 / 0 |

逐项严格门槛未通过，不能把几何平均加速视为所有 API 达标，也不能发布 v0.7.0。

## 优先慢项

全量公开 API 的最低中位加速比：Heikin-Ashi 1M 0.511×；Supertrend 1K/100K/1M 为 0.533×/0.617×/0.619×；ERI 1M 0.588×；RVI 1K/100K/1M 为 0.635×/0.681×/0.684×；Coppock 1K/100K/1M 为 0.660×/0.710×/0.705×；Keltner Channels 1K 0.661×；Evening Star 1M 0.662×；CVI 1K 0.671×；MACDFIX 1M 0.675×。

公式/核心集中慢项：ATR14 8 个案例中位数为 TA-Lib 的 0.752×–0.886×；KAMA20 8 个案例为 0.789×–0.976×；MACD 四档为 0.735×/0.918×/0.979×/0.897×；其余包括 TEMA20、DEMA20、SAR、TRANGE、WMA20、OBV 和若干 1K 短输入案例。详细逐项值与 20 轮范围在 summary.md 中。

## 原始门禁

- [公式/核心 20 轮汇总](talib-current-final-multiround-20-2026-12-01/release-formula-core/summary.md) · [机器数据](talib-current-final-multiround-20-2026-12-01/release-formula-core/summary.json)
- [全部公开重叠 API 20 轮汇总](talib-current-final-multiround-20-2026-12-01/all-current-public-overlap/summary.md) · [机器数据](talib-current-final-multiround-20-2026-12-01/all-current-public-overlap/summary.json)
- [完整门禁清单](talib-current-final-multiround-20-2026-12-01/summary.json)

## 优化顺序

1. 先针对 ATR14、KAMA20、MACD 及 1K 短输入热点做共享内核/FFI 路径优化；每个候选采用至少 20 轮交替配对并检查边界与 parity。
2. 再处理全量慢项中持续低于 0.75× 的复合指标和蜡烛图；减少重复滚动扫描、临时数组和 Python/Rust 边界成本，保留低频/NaN 分支语义。
3. 每批候选通过定向配对后重建 wheel，重新跑完整严格门禁。只有 41/160 与 175/603 慢项均降为 0，且后续因子库验证、回归和发行包检查完成，才进入发布步骤。
