# TA-Lib 性能门禁最新结果（2026-11-30）

## 公式/核心工作负载

对 TA-Lib Python/C 0.8.1 的 32 个核心指标和 8 条代表公式，在 1K、10K、100K、1M 四档输入上独立运行 20 轮，共 3,200 个观测。结果为 0 API 错误、0 parity 失败，160 个案例的中位速度比全部严格高于 1；逐案例中位几何均值为 1.883678×。

详情见[20 轮公式/核心报告](talib-multiround-20-2026-11-30/release-formula-core/summary.md)。这 8 条代表公式不代表 WQ101 或 GTJA Alpha191 的全部公式。

## 全部同名公开 API

201 个 API × 1K/100K/1M × 20 轮，共 12,060 个观测，0 API 错误、0 parity 失败，逐案例中位几何均值 1.921817×。唯一慢于 TA-Lib 的案例中位数为 ULTOSC@1M：0.994607×，9/20 轮更快，Finkit/TA-Lib 中位延迟约 4,947/4,867 微秒。

详情见[20 轮公开 API 报告](talib-multiround-20-2026-11-30/all-current-public-overlap/summary.md)。全量集合的整体几何均值不能代替逐项达标结论。

## 已接纳的热点优化

| API | 输入 | 中位速度比 | 结果 |
|---|---:|---:|---|
| WAD | 100K / 1M | 1.017× / 1.311× | 五轮 parity 通过，各档 5/5 更快 |
| CMOU | 100K / 1M | 2.697× / 1.617× | 五轮 parity 通过，各档 5/5 更快 |

细项见[WAD 五轮报告](talib-wad-inline-focus-2026-11-28/summary.md)与[CMOU 五轮报告](talib-cmou-avx2-focus-2026-11-28/summary.md)。

## 已撤回的候选

- OBV AVX2 前缀和候选：1M 中位 0.841×，[五轮记录](talib-obv-avx2-focus-2026-11-28/summary.md)。
- OBV 有序 delta 候选：1M 中位 0.993×，[五轮记录](talib-obv-ordered-delta-focus-2026-11-28/summary.md)。
- OBV 融合标量路径聚焦：1M 中位 1.007×、7/10 轮更快，[十轮记录](talib-obv-baseline-focus-2026-11-28/summary.md)。
- ULTOSC 常量专门化候选：复测无稳定收益，已从最终源码移除；当前通用环缓存路径仍是 1M 全量门禁慢项。

## 发布与因子库验证范围

Rust release 测试、Python 绑定测试与目录生成检查均已通过。Alpha360 有固定上游表达式夹具；WQ101/GTJA Alpha191 已有完整目录和运行测试，但外部独立逐式数值金标仍需补强。WQ101/GTJA191 权利状态未确认，包内声明不构成授权。

上述性能证据来自本地 Windows wheel 和固定合成数据，不代表所有硬件、输入或因子库均快于 TA-Lib。因子矩阵与 WQ/GTJA 公式库没有逐因子同构的 TA-Lib 实现；它们应另用固定面板基准和对应参考语义验收。
