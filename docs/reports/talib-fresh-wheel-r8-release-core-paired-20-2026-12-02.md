# TA-Lib 核心/公式 20 轮门禁：r8

日期：2026-12-02<br>
候选：r8 本地 wheel；r7 本地 wheel 用作配对基线<br>
参考：TA-Lib Python/C 0.8.1

## 范围与结果

将 35 个核心指标与公式名称按 1K、10K、100K、1M 输入长度测量，共 160 个观测，每个观测 20 轮交替配对。候选与 TA-Lib 之间的结果为：

- API 错误：0
- parity 失败：0
- 中位 speedup ≤ 1.0 的观测：0 / 160
- 最低中位 speedup：1.0136×（OBV，100K）

所有核心/公式门禁项的候选中位执行速度均快于 TA-Lib。逐轮及逐项数据见[机器可读汇总](talib-fresh-wheel-r8-release-core-paired-20-2026-12-02/summary.json)；候选和基线的报告按轮保存在同目录。

公开 API 的 603 × 20 全量结果见[主报告](talib-fresh-wheel-r8-public-paired-20-2026-12-02.md)。
