# v0.7.0 Linux TA-Lib 门禁失败分析

## 运行基线

- PR #46：[`codex/factor-libraries-v0.7.0-sanitized`](https://github.com/coeasy/finkit/pull/46)
- Head commit：`3fd86f9f4c3003185f290b19f9bc4a057d43f29b`
- [GitHub Actions 运行](https://github.com/coeasy/finkit/actions/runs/46796864429)，作业 `installed-wheel-gate`
- Ubuntu 22.04、Python 3.12.16、NumPy 2.3.3、TA-Lib Python/C 0.8.1、仓库 Rust 1.98.1
- 每个观测交替测量 20 轮，按每个 API 与数组长度的中位速度判定；门禁要求每项均严格快于 TA-Lib

## 结果

| 范围 | 逐项中位数 | 20 轮观测 | API 错误 | 数值 parity 失败 | 慢项 | 几何平均速度比 |
|---|---:|---:|---:|---:|---:|---:|
| 核心指标与代表公式 | 160 | 3,200 | 0 | 0 | 54 | 1.2114× |
| TA-Lib 同名公开 API（201 项 × 3 种长度） | 603 | 12,060 | 0 | 0 | 211 | 1.3517× |

公开 API 慢项中，蜡烛形态占 61 项，其余 150 项分布于价格变换、滚动统计、动量、波动率、趋势与累计量指标。93 个公开 API 至少在一种长度上变慢，52 个 API 在 1K、100K、1M 三种长度都慢。错误和 parity 均为零，失败原因是性能门槛本身。

## 最慢的公开 API 观测

| API | 慢的长度数 | 最低 TA-Lib/Finkit 中位速度比 |
|---|---:|---:|
| RVI | 3/3 | 0.537× |
| SUPERTREND | 3/3 | 0.566× |
| CDLENGULFING | 3/3 | 0.572× |
| PERCENTRANK | 3/3 | 0.638× |
| TRIX | 3/3 | 0.654× |
| CUMSUM | 2/3 | 0.671× |
| CDLEVENINGSTAR | 3/3 | 0.671× |
| CDLTRISTAR | 3/3 | 0.677× |
| CDLMATCHINGLOW | 3/3 | 0.693× |
| CDL3OUTSIDE | 3/3 | 0.693× |
| WCLPRICE | 3/3 | 0.695× |
| RMA | 3/3 | 0.696× |
| HA | 3/3 | 0.704× |
| AVGPRICE | 3/3 | 0.713× |
| CDLTASUKIGAP | 3/3 | 0.724× |
| MEDPRICE | 3/3 | 0.727× |
| WAD | 3/3 | 0.732× |
| CMF | 3/3 | 0.741× |
| CDL3INSIDE | 3/3 | 0.743× |
| SQRT | 3/3 | 0.752× |

核心/公式慢项主要包括 ATR14（公式与指标）、KAMA20（公式与指标）、STD20、STDDEV20、CORREL30、OBV、MACD、ADOSC、TEMA20 和 NATR14；慢项最差的是 ATR14 公式 @1K（0.695×）。

## 统一优化顺序

1. **先修复大幅落后项：**RVI、SUPERTREND、蜡烛形态、PERCENTRANK、TRIX、CUMSUM；针对每种算法确认输入扫描、递推状态、临时数组和 Python 返回转换的耗时来源。
2. **再收敛递推与滚动核：**ATR/RMA/KAMA、标准差、相关系数、MACD/ADOSC/TEMA/NATR；能融合则融合计算，避免重复预扫描和中间数组，保留原有预热、NaN、无穷值及数值顺序契约。
3. **处理逐元素和短数组项：**AVGPRICE/MEDPRICE/WCLPRICE/SQRT 等按长度选择实测更优的标量或 SIMD 路径，避免为大数组准备过程拖慢 1K 输入。
4. **系统处理蜡烛形态：**共享滚动 candle-setting 状态和输入读取，消除逐 bar 重复 helper/Option 构造；每个 pattern 仍须与 TA-Lib 逐元素一致。
5. **统一复验与收敛：**每次候选都保留配对多轮报告；局部结果不得覆盖 Linux 20 轮完整门禁。只有 160 个核心/公式中位数和 603 个公开 API 中位数全部严格大于 1.0×，并且 API/parity 错误为零，才解除发布阻塞。

Windows x64 本地最终 wheel 的零慢项结果仅适用于其测试环境。不同 CPU 和编译目标存在差异，v0.7.0 仍以 Linux 安装 wheel 严格门为当前跨平台发布阻塞项；本次没有创建 v0.7.0 tag 或发布资产。
