# TA-Lib 公开 API 全量 20 轮门禁：r8

日期：2026-12-02<br>
Finkit 版本：`0.7.0`（本地 wheel，未发布）<br>
Wheel SHA-256：`6474D49E52AB7802CEFA4DDA3615346A8ABEAD0333FB5F47EC0B003F6E7E6E68`<br>
Rust 扩展 SHA-256：`FFCE41B10B73E1D816AFE0B60983E08D9C14E8418535A596F9D1FC6C9FD86469`

## 范围与方法

- TA-Lib 同名公开 API：201 个。
- 输入长度：1K、100K、1M；共 603 个 API/长度观测。
- 每个观测 20 轮交替测量 Finkit 与 TA-Lib；发布判断使用每项中位 speedup。
- 参考实现：TA-Lib Python/C 0.8.1；Python 3.13.13；Windows x64。

## 结果

| 项目 | 结果 |
|---|---:|
| 覆盖 API / 观测 | 201 / 603 |
| API 错误 | 0 |
| parity 失败 | 0 |
| 中位 speedup ≤ 1.0 的观测 | 0 / 603 |
| 几何平均 speedup | 2.0362× |
| 最低中位 speedup | 1.0143×（OBV，100K）|

因此本轮严格性能条件——每个公开重叠 API/长度组合的中位执行速度均快于 TA-Lib——通过。该结论对应上表的输入、机器、Python/TA-Lib 版本与本地 wheel，不代表所有硬件上的绝对性能承诺。

本门禁只比较有同名 TA-Lib 对应项的 API；WQ101、GTJA Alpha191 等独有公式没有一一对应的 TA-Lib API，需另用固定数据、独立金标和统一吞吐基准验收，不能从这 603 项推断其全部已快于 TA-Lib。

机器可读逐项数据：[JSON 报告](talib-fresh-wheel-r8-public-paired-20-2026-12-02.json)。

## 相关验证

- [核心/公式 20 轮门禁](talib-fresh-wheel-r8-release-core-paired-20-2026-12-02.md)：35 个名称、4 种长度、160 个观测，零慢项。
- [LINEARREG_SLOPE 专项复测](talib-fresh-wheel-r8-linearreg-slope-paired-20-2026-12-02.md)：用于核验 r7 唯一的临界慢项。
- 隔离安装该 wheel 后，`ffi/python-binding/tests`：202 passed。

性能门禁通过不等于所有论文因子公式已经逐项完成独立金标、语义审计或再分发许可核验。WQ101、GTJA Alpha191 的相关工作仍按因子库计划单独跟踪；本 wheel 未发布。
