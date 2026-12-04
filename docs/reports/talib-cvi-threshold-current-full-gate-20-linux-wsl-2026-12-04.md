# 当前候选完整 TA-Lib 严格门禁：CVI 阈值更新后（2026-12-04）

## 环境与覆盖

- Fedora 44 / WSL2 / Linux x86_64，AMD Ryzen 7 8700G；Python 3.14.10、NumPy 2.5.5、TA-Lib Python/C 0.8.1、rustc 1.100.0。
- Candidate wheel SHA-256：`aa580e09c2f30e0a1aed83d6e60c25b972829802bc947afb3adf26384980032a`。
- 核心/代表公式：160 案例 × 20 轮 = 3,200 次观测。
- 公开 TA-Lib 同名 API：201 个 API × 1K/100K/1M = 603 案例 × 20 轮 = 12,060 次观测。

## 结果

| 范围 | 慢于 TA-Lib | 按长度慢项 | 几何平均 speedup | API 错误 | parity 失败 |
|---|---:|---|---:|---:|---:|
| 核心/代表公式 | 27/160 | 1K: 10；10K: 5；100K: 6；1M: 6 | 1.314865× | 0 | 0 |
| 公开同名 API | 125/603 | 1K: 51；100K: 30；1M: 44 | 1.500838× | 0 | 0 |

逐案例严格门仍未通过，不能发布。最慢公开项为 HA@1M (0.589×)、ERI@1M (0.691×)、SUPERTREND@1K (0.699×)、MACDFIX@1M (0.726×)、KC@1K (0.750×)、CDLTASUKIGAP@1M (0.760×)、RVI@1K (0.760×) 和 WCLPRICE@1K (0.760×)。核心重项为 KAMA20@1K（公式 0.79×、指标 0.81×）、ATR14 公式@1K (0.86×) 和 SAR。

本轮 CVI@1K/100K/1M 均快于 TA-Lib，分别为 1.203×/1.403×/1.351×；CVI@1K 已从前一轮慢项清单中移除。对比前一轮，公开慢项净增 1：移除 CVI@1K、RSI@1K，新增 ADD@1K、CDLMATHOLD@1K、ZLEMA@100K；核心慢项减少 2（移除 ATR14 指标@1M、DEMA20 公式@1K）。这些逐案例中位数仍需按固定 runner 复核，不能仅用慢项总数判断单个局部优化的因果效果。

## 原始数据

- [全量门禁 manifest](talib-current-cvi-threshold-20-linux-wsl-2026-12-04/summary.json)
- [公开 API 慢项与逐轮汇总](talib-current-cvi-threshold-20-linux-wsl-2026-12-04/all-current-public-overlap/summary.md)
- [公开 API 机器摘要](talib-current-cvi-threshold-20-linux-wsl-2026-12-04/all-current-public-overlap/summary.json)
- [核心/公式慢项与逐轮汇总](talib-current-cvi-threshold-20-linux-wsl-2026-12-04/release-formula-core/summary.md)
- [核心/公式机器摘要](talib-current-cvi-threshold-20-linux-wsl-2026-12-04/release-formula-core/summary.json)

所有逐轮记录和运行日志保存在上述目录。此 WSL 安装 wheel 门禁是当前候选分诊；发布前仍须在最终提交和 Linux CI 安装 wheel 上重跑完整门禁。
