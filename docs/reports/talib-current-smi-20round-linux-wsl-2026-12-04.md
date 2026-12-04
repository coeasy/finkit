# 当前候选完整 TA-Lib 严格门禁（2026-12-04）

本报告复核工作树中的当前安装 wheel 候选：ERI AVX2 四行分块与 SMI 掩码环形队列均已包含。Wheel SHA-256：`81b02f74f4e1d21cdd950da10be94029f956b521e2674313215cfb49b5996fab`。

## 环境与方法

- Fedora 44 / WSL2 / Linux x86_64，AMD Ryzen 7 8700G
- Python 3.14.10，NumPy 2.5.5，TA-Lib Python/C 0.8.1
- `scripts/run_talib_multiround_gate.py`，20 轮逐案例中位门禁
- 公开同名 API：201 个 API × 1K/100K/1M，共 603 案例、12,060 轮观测
- 核心/代表公式：160 案例 × 20 轮，共 3,200 轮观测

该 WSL 复核用于当前候选的完整分诊；发布前仍须在最终提交和 Linux CI 安装 wheel 上重新执行发布工作流。

## 结果

| 范围 | 案例数 | 慢于参考实现 | 按长度慢项 | 几何平均加速 | API 错误 | 数值差异 |
|---|---:|---:|---|---:|---:|---:|
| TA-Lib 同名公开 API | 603 | 124 | 1K: 51；100K: 29；1M: 44 | 1.5028× | 0 | 0 |
| 核心/代表公式 | 160 | 29 | 1K: 11；10K: 5；100K: 6；1M: 7 | 1.3151× | 0 | 0 |

严格门要求每个案例的中位延迟都快于参考实现；几何平均超过 1× 不足以通过。当前两组都未通过。

## 当前慢项示例

公开 API 中较慢的案例：

| API | 长度 | Finkit / TA-Lib |
|---|---:|---:|
| HA | 1M | 0.59× |
| ERI | 1M | 0.69× |
| SUPERTREND | 1K | 0.70× |
| CVI | 1K | 0.73× |
| MACDFIX | 1M | 0.72× |
| SMI | 1M | 0.79× |
| VORTEX | 1M | 0.79× |

核心/代表公式慢项以 KAMA20、ATR14、SAR 及短输入的平滑指标为主；最慢案例为 KAMA20@1K：公式表达式 0.78×、指标 API 0.80×。

## 结论与原始数据

ERI 和 SMI 的单项 40 轮配对优化均保持 0 API/parity 错误，但仍有慢于 TA-Lib 的长度；整库更有 124 个公开 API 案例和 29 个核心/公式案例未达严格速度门。当前候选不能作为符合“全部快于 TA-Lib”要求的版本发布。

完整机器汇总见[20 轮门禁摘要](talib-current-smi-20round-linux-wsl-2026-12-04/summary.json)，公开 API 与核心公式逐轮结果分别见[公开 API 摘要](talib-current-smi-20round-linux-wsl-2026-12-04/all-current-public-overlap/summary.md)和[核心/公式摘要](talib-current-smi-20round-linux-wsl-2026-12-04/release-formula-core/summary.md)。WorldQuant 101 公式不在本次源码、金标或发行范围内。
