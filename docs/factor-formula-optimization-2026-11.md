# 因子与公式性能统一优化计划（2026-11）

## 目标与比较规则

目标是在固定 release 基准环境中，让 Finkit 与 TA-Lib 语义一致的每个公开指标、公式和计算因子都逐项快于 TA-Lib。统一门禁对每个函数分别记录 1K、100K、1M 输入的中位延迟；只有三种规模都更快、输出掩码相同且数值通过 parity，才算完成该项。几何平均只作整体描述，不能抵消单项回退。

Alpha158/Alpha360 和用户自定义因子库没有 TA-Lib 同构的“整库因子”实现，因此用 Qlib/固定参考矩阵验数，分别记录冷启动、稳定态总耗时、吞吐和峰值内存。单因子和公式执行则与其等价的 TA-Lib 指标逐项对照。

> **最新源码权威结果（2026-11-28）：**刷新远端后 `main` 与 `origin/main` 同步。全量 201 个同名 API × 1K/100K/1M 做五轮独立复测，3,015 个观测为 0 API 错误、0 parity 失败；每案例五轮中位数的几何平均 1.92375×。唯一中位速度比不大于 1 的案例为 OBV@1M（0.99968×）；后续聚焦十轮中位数 1.00731×，仍属于临界项。WAD@100K/1M 的五轮中位 speedup 分别为 1.017×/1.311×，CMOU@100K/1M 为 2.697×/1.617×，两项均 5/5 轮快于 TA-Lib。详见[全量五轮与最终复核](reports/talib-final-performance-2026-11-28.md)、[逐案例机器报告](reports/talib-full-multiround-cmou-avx2-2026-11-28/summary.json)及[公式入口门禁](reports/talib-formula-gate-repeat-2026-11-28.md)。Alpha360 基于 Qlib 固定表达式的 61×360 夹具逐格通过，但独立运行时参考仍待补；WQ101/GTJA191 逐式独立金标未完成，GTJA 36 条差异已分类但未逐式裁决。因此严格发布门禁未关闭，也尚未发布新版本。

下文按日期保存候选与历史基准快照；遇到旧数据与本节冲突时，以本节指向的最新机器结果和报告为准。

> **历史 binary SIMD 候选记录：**旧候选报告覆盖 603 项、0 API 错误、0 parity 失败，几何平均 1.689×，96 项单轮慢于 TA-Lib（1K/100K/1M 为 76/14/6）。该记录已由上面的当前源码重建结果取代；旧慢项表见[历史逐项明细](reports/talib-all-current-gate-2026-11-28-binary-simd-candidate-summary.md)，配对结果见[算术 SIMD 复测](reports/binary-simd-repeat-2026-11-28.md)。
> **随后短输入极值候选已撤回：**MIN/MAX 在 1K 输入改用单调队列，五轮中位数分别慢至原路径的 3.04× / 2.94×；详见[配对报告](reports/extrema-short-input-candidate-2026-11-28.md)。全量权威结果仍为 binary SIMD 候选，未采用该回退路径。

## 基线

- 采集日期：2026-11-27。
- 环境：Windows 11 x86_64、Python 3.13.13、NumPy 2.5.3、Finkit 0.6.0 release、TA-Lib Python/C 0.8.1。
- 最终源码全量公开接口复测：201 个匹配函数 × 3 个长度 = 603 组；最新源码构建 0 API 错误、0 parity 差异；36 项慢于 TA-Lib，几何平均 speedup 1.864×。此前两轮慢项为 29 / 32。结果受系统负载影响，临界项在完整轮次间波动。
- 2026-11-28 接纳版复测：见后文“2026-11-28 更新”。该轮在 ULTOSC 已接纳优化源码上重新构建扩展；20 个慢项（1K/100K/1M 为 1/11/8），几何平均 1.874×。NVI/PVI AVX2 NaN 预扫描候选未获接纳。
- 最新核心指标/公式门禁：32 个指标 + 8 个编译公式 × 3 个长度 = 120 组；独立运行五轮后，五轮聚合的每案例中位速度比均小于 1，24 个公式观测全部快于等价参考。单轮指标超限会在 ADX14@100K 与 OBV@1M 间变化，见[五轮汇总](reports/talib-formula-gate-repeat-2026-11-28.md)。
- Alpha158 `evaluate_all` 158 因子稳定态约 14.28 / 148.09 / 1587.54 ms（1K / 10K / 100K）；Alpha360 1K / 10K 矩阵约 0.50 / 4.95 ms。输入借用与矩阵直写已落地，但 Alpha158 计算仍以 158 个独立计划为主，跨因子中间结果尚未共享。

### 逐项慢项清单

表中 speedup = TA-Lib 延迟 / Finkit 延迟；小于 1 表示 Finkit 更慢。数值为基线中位数，单位 µs。

| 函数 | 输入长度 | Finkit µs | TA-Lib µs | speedup | 初步根因类别 |
| --- | ---: | ---: | ---: | ---: | --- |
| CORREL | 1K | 6.24 | 6.08 | 0.974 | 小输入滚动统计状态/分配开销 |
| MIDPRICE | 1K | 3.03 | 2.71 | 0.894 | 固定周期未走专用窗口路径 |
| VAR | 1K | 3.10 | 2.79 | 0.900 | 通用滚动方差状态的短输入开销 |
| HMA | 1K / 10K / 100K | 4.53 / 37.11 / 372.25 | 4.28 / 31.77 / 309.70 | 0.945 / 0.856 / 0.832 | 多层 WMA 中间数组与多次扫描 |
| HA | 1K / 10K / 100K | 3.85 / 29.53 / 784.25 | 3.12 / 16.80 / 630.47 | 0.811 / 0.569 / 0.804 | 4 路输出的初始化、临时结果和绑定转换 |
| STOCHRSI | 1K / 10K | 9.27 / 77.72 | 8.75 / 72.67 | 0.944 / 0.935 | RSI、极值、平滑串接产生中间向量 |
| CDLEVENINGDOJISTAR | 1K / 10K / 100K | 4.49 / 39.42 / 389.27 | 3.78 / 26.52 / 252.48 | 0.842 / 0.673 / 0.649 | 三组蜡烛平均状态及分类循环 |
| CDLMORNINGDOJISTAR | 1K / 10K / 100K | 4.79 / 39.71 / 387.71 | 4.53 / 26.53 / 249.79 | 0.947 / 0.668 / 0.644 | 与 Evening Doji Star 共用的滚动实体统计 |
| VORTEX | 10K / 100K | 26.93 / 511.12 | 25.07 / 468.99 | 0.931 / 0.918 | TR/VM 与滚动聚合多 pass |
| AVGDEV | 10K / 100K | 94.18 / 969.16 | 91.80 / 921.05 | 0.975 / 0.950 | 每个窗口重复计算绝对偏差 |
| NVI | 10K / 100K | 9.70 / 105.24 | 8.02 / 72.43 | 0.826 / 0.688 | 累积递推与输出全零初始化 |
| PVI | 10K / 100K | 11.96 / 116.25 | 9.70 / 87.71 | 0.812 / 0.754 | 累积递推与输出全零初始化 |
| WAD | 10K / 100K | 7.80 / 77.17 | 7.35 / 64.48 | 0.941 / 0.835 | 递推输出初始化/边界分支 |
| CMF | 10K / 100K | 22.36 / 215.16 | 20.44 / 190.62 | 0.914 / 0.886 | money-flow volume 中间数组与 rolling sum |
| LINEARREG_SLOPE | 10K | 15.63 | 15.22 | 0.974 | 临界规模单项，需复测归因 |
| ULTOSC | 10K / 100K | 43.13 / 441.73 | 41.07 / 392.11 | 0.952 / 0.888 | 三种周期的 buying-pressure/TR 重复扫描 |
| ATAN | 10K | 61.37 | 35.55 | 0.579 | 小/中向量并行调度开销或 libm 调用成本 |
| EXP | 10K | 30.14 | 27.06 | 0.898 | 小/中向量并行调度开销或 libm 调用成本 |
| LN | 10K / 100K | 41.14 / 530.00 | 32.33 / 491.40 | 0.786 / 0.927 | 正数验证与变换路径/并行阈值 |
| TANH | 10K | 27.95 | 21.86 | 0.782 | 小/中向量并行调度开销或 libm 调用成本 |
| CVI | 100K | 433.63 | 403.37 | 0.930 | 多重平滑和 ROC 中间向量 |
| PVT | 100K | 100.79 | 97.86 | 0.971 | 递推/输出初始化，收益空间小 |
| MAX | 100K | 76.48 | 75.63 | 0.989 | 临界回归，优先复测后决定是否改动 |
| MIN | 100K | 75.52 | 72.34 | 0.958 | 临界回归，优先复测后决定是否改动 |
| MINMAX | 100K | 145.54 | 144.18 | 0.991 | 两路输出和窗口状态，优先复测 |

说明：此表保留初轮基线（42 个慢观测、按函数合并 25 个函数），用于还原本轮开始时的状态；“初步根因类别”是待验证假设，不代表已经定位。后续以同机同版本复测和下表为准。

## 本轮优化后复测结果

- 复测环境与上方基线相同：TA-Lib Python 0.8.0 / C 0.8.1；覆盖 201 个匹配接口 × 1K/10K/100K，共 603 项。
- 201 项全部调用成功，缺项 0；数值、输出形状和 NaN 掩码 parity 失败 0。
- 几何平均 speedup（TA-Lib 延迟 / Finkit 延迟）为 **1.868×**。严格逐项门禁仍有 **38 项较慢**，分布于 **25 个函数**；其中若干接近持平，仍按严格标准计为未通过。
- 相较初轮基线的 42 项慢观测减少 4 项（9.5%）；这不是全项达标。不同函数族的优化收益不均，不能用几何平均代替逐项验收。

下表给出所有剩余慢观测的实测中位数，时间单位为 µs；speedup 小于 1 表示 Finkit 较慢。

| 函数 | 输入长度 | Finkit µs | TA-Lib µs | speedup |
| --- | ---: | ---: | ---: | ---: |
| ACOS | 10,000 | 40.65 | 39.08 | 0.961× |
| AD | 10,000 | 12.24 | 12.21 | 0.997× |
| ADR | 100,000 | 123.68 | 123.52 | 0.999× |
| ASIN | 10,000 | 44.84 | 44.24 | 0.987× |
| AVGDEV | 10,000 | 94.59 | 91.50 | 0.967× |
| AVGDEV | 100,000 | 949.86 | 903.33 | 0.951× |
| CMF | 10,000 | 22.26 | 20.29 | 0.912× |
| CMF | 100,000 | 213.12 | 188.53 | 0.885× |
| CORREL | 1,000 | 6.20 | 5.97 | 0.963× |
| CORREL | 100,000 | 575.68 | 528.19 | 0.917× |
| COSH | 10,000 | 73.22 | 71.35 | 0.975× |
| CVI | 100,000 | 409.20 | 388.92 | 0.950× |
| HA | 1,000 | 3.52 | 3.04 | 0.863× |
| HA | 10,000 | 26.19 | 16.54 | 0.631× |
| HA | 100,000 | 697.45 | 600.81 | 0.861× |
| HMA | 1,000 | 4.48 | 4.21 | 0.939× |
| HMA | 10,000 | 36.56 | 31.77 | 0.869× |
| HMA | 100,000 | 375.53 | 306.70 | 0.817× |
| LN | 10,000 | 31.83 | 31.14 | 0.978× |
| LOG10 | 10,000 | 33.83 | 32.99 | 0.975× |
| MARKETFI | 100,000 | 96.24 | 95.16 | 0.989× |
| MIDPRICE | 1,000 | 3.10 | 2.74 | 0.883× |
| MIN | 100,000 | 73.20 | 69.16 | 0.945× |
| NVI | 10,000 | 8.78 | 7.95 | 0.905× |
| NVI | 100,000 | 90.53 | 71.81 | 0.793× |
| PVI | 100,000 | 91.64 | 88.02 | 0.960× |
| SIN | 10,000 | 35.67 | 35.43 | 0.993× |
| SINH | 10,000 | 73.20 | 70.64 | 0.965× |
| STOCHRSI | 1,000 | 8.90 | 8.49 | 0.953× |
| STOCHRSI | 10,000 | 76.33 | 69.69 | 0.913× |
| ULTOSC | 1,000 | 5.44 | 5.35 | 0.983× |
| ULTOSC | 10,000 | 43.09 | 40.81 | 0.947× |
| ULTOSC | 100,000 | 422.30 | 392.58 | 0.930× |
| VAR | 1,000 | 3.06 | 2.76 | 0.903× |
| VORTEX | 10,000 | 27.54 | 24.97 | 0.907× |
| VORTEX | 100,000 | 478.69 | 428.12 | 0.894× |
| WAD | 10,000 | 10.11 | 8.27 | 0.818× |
| WAD | 100,000 | 76.27 | 64.55 | 0.846× |

### 慢项成因分组

- **滚动统计与短序列开销：** CORREL、MIDPRICE、VAR 在 1K 有慢观测；AVGDEV 在 1K/10K/100K 均有慢观测。统计函数在短序列上验证和状态初始化占比更高，AVGDEV 还需重算窗口内绝对偏差。
- **多阶段或多输出路径：** HMA 在当前三档基准中仅 1K 观测落后；流式最终 WMA 已移除全长差值临时数组，最新 Finkit 中位时间为 4.48 / 36.56 / 375.53 µs。HA 包含四路输出和串行开盘递推；STOCHRSI、ULTOSC、VORTEX、CVI、CMF 涉及多组滚动状态或中间序列。
- **数学映射：** ACOS、ASIN、COSH、LN、LOG10、SIN、SINH 在本轮至少一个规模慢；部分差值受微秒级计时波动影响，需要跨进程复测。
- **量价递推与线性项：** AD、ADR、MARKETFI、NVI、PVI、WAD 有慢观测，CMF 还要维护滚动资金流。串行状态依赖不能靠并行化消除，应继续剖析循环和输出包装。
- **计时波动：** 本轮 603 项有 38 个慢项，前几次完整进程测量落在 32–39 项。靠近 1.0 的条目对 CPU 频率和后台负载敏感；表格逐轮记录门禁事实，性能结论应在固定电源和负载下复测。

核心指标/公式门禁另有 120 项（32 指标 + 8 编译公式 × 3 个规模）：parity 0 失败、公式 24 项全部逐项快于 TA-Lib；仅 MIDPRICE14、VAR20、CORREL30 的 1K 观测未严格快于 TA-Lib。Alpha158 分组计划和单因子输出逐列完全一致；分组批量计算在 1K/10K/100K 分别测得约 12.80 / 143.67 / 1411.82 ms，对比分组前记录的 14.28 / 148.09 / 1587.54 ms，分别改善约 10.4% / 3.0% / 11.1%。

## 统一改进计划与执行顺序

### P0：固定基准与安全门禁

- 使用 TA-Lib Python 0.8.0 / C 0.8.1 固定 201 项参照，保留 1K/10K/100K 三档。
- 每项对比延迟、输出形状、NaN 掩码、数值误差；慢项与 parity 失败分别失败退出。
- 保留 Alpha158/360 的固定 Qlib 对照、首次调用/热调用和内存记录。

### P1：消除短向量和多输出的固定开销

- 按长度实测 Rayon 阈值；短数组走串行循环，只有任务足以覆盖调度成本时才并行。
- 将 HA、NVI/PVI/WAD/PVT 等递推结果改为一次写完的未初始化输出缓冲；Python 绑定直接写最终 NumPy 输出，避免重复零填充和复制。
- 为 MIDPRICE、VAR、CORREL 增加短输入/固定周期低分配快路，同时保留非有限值与数值稳定 fallback。

### P2：融合多阶段时间序列公式

- HMA：融合两个输入 WMA 状态，只保留 final WMA 所需的一条差值 scratch。
- STOCHRSI：组合 RSI 递推、窗口极值和信号平滑，减少完整中间列的分配与遍历。
- VORTEX/ULTOSC/CVI/CMF：共享 TR/方向变化/滚动总和，一次扫输入并直接写最终结果。
- AVGDEV：消除窗口搬移和重复均值工作；对常用小窗口尝试栈内循环/批量绝对偏差 kernel，长窗口保留通用 fallback。

### P3：优化递推型量价指标

- NVI/PVI/WAD/PVT：使用无零填充输出、预计算必要常量、简化循环边界；保证 period/首值/零值语义不变。
- 对收益小于噪声的临界项（MAX/MIN/MINMAX、PVT、LINEARREG_SLOPE）重复测量；若中位数无法稳定领先，分析器件差异后再定专用实现，不为一轮偶然计时增加复杂代码。

### P4：优化蜡烛图与数学函数

- Morning/Evening Doji Star 共用前置滚动 body/range 更新骨架，比较现有环形状态与 TA-Lib 同序滑动累积；减少重复输入读取和分支。
- 数学变换按输入长度调整 Rayon 阈值；短输入用直接 libm map，中长输入才并行。对 ATAN/EXP/LN/TANH 分离测量分配、计算与调度成本，不使用降低精度的近似函数。

### P5：因子库执行与共同子表达式

- 已完成 NumPy 输入借用、上下文复用、Alpha158 编译计划缓存和 Alpha158/360 最终矩阵直写。
- 在现有单公式 CSE 之上增加 Alpha158 多输出/批量计划的跨因子共享设计，先以 158 列 Qlib parity 验证，再和当前独立计划路径对比耗时/峰值内存；只有同时省时且保留单因子调用 API 的方案才合并。
- 已记录 FactorLibrary 全量 158 列、Alpha158/Alpha360 FeatureSet 矩阵、WQ101 与 GTJA191 面板的 cold/warm 延迟及峰值 RSS；15 组工作负载和采样方法见 [性能报告](factor-formula-performance.md) 与机器记录 `dist/bench/factor-library-memory-2026-11-27.json`。
- GTJA Alpha191 已把 191 个表达式预编译并接入面板；单预测变量 rolling REGBETA 以充分统计量递推，派生字段与面板输入按上下文缓存。Rust release 的 250 日 × 16 标的基线为 128.22 ms 中位数、约 5.96M 输出单元/秒；Python 侧已记录 250×16、1,000×50、2,000×50 的 cold/warm 与峰值 RSS。GTJA 复合公式没有逐项同构的 TA-Lib 对照，只对其中同语义的基础算子使用 TA-Lib 严格速度门禁。

## 2026-11-30 二十轮 TA-Lib 门禁

TA-Lib 0.8.1 安装 wheel 对照覆盖 201 个同名入口 × 1K/100K/1M，共 12,060 个配对观测；0 API 错误、0 parity 失败，逐案例中位数的几何均值为 1.921817×。唯一中位慢项为 ULTOSC@1M（0.994607×）。公式/核心门禁覆盖 32 个核心指标和 8 条代表公式 × 4 个长度 × 20 轮，共 3,200 个观测，所有案例中位数严格快于 TA-Lib。机器明细见[公式/核心报告](reports/talib-multiround-20-2026-11-30/release-formula-core/summary.md)与[全量同名 API 报告](reports/talib-multiround-20-2026-11-30/all-current-public-overlap/summary.md)。这不代表 WQ101/GTJA191 的 292 条公式已有同构 TA-Lib 逐因子性能对照。

| 性能集合 | 覆盖 | 中位结果 | 未达标案例 |
| --- | ---: | ---: | --- |
| 公式/核心 | 40 个函数/公式 × 4 个长度 × 20 轮 | 160 个案例中位数全部 > 1；几何均值 1.883678× | 无 |
| 同名公开 API | 201 个 API × 3 个长度 × 20 轮 | 几何均值 1.921817× | ULTOSC@1M：0.994607× |

AD 的 AVX2 分块计算保留逐项标量累计次序，定向测试 parity 通过；CMF 对资金流量计算分块向量化、滚动状态仍按时间顺序更新。ADX 有限输入快路移除了每行 `Option` 早退并改用等价乘法递推。NVI/PVI 将有限价格更新化简为一比率乘法，WAD 在大数组启用 AVX2 前缀扫描；这些改动降低了部分基准时间，但仍有慢项。CVI 的 1M 定向复测中，EMA + ROC 分阶段路径三次约快 1.14–1.27×，融合路径三次约慢 1.04–1.11×；当前按长度选择短序列融合、长序列分阶段。全量最新报告中 CVI 在 100K/1M 分别约快 1.50×/1.27×，不过在 1K 仍比 TA-Lib 慢约 3%。HA SIMD 候选没有稳定提速，已撤回。全量轮次慢项数在 29–36 之间变化，CPU 负载会影响临界项，发布判定仍以严格整库门禁为准。

本轮额外对照了候选路径：NVI/PVI 缓存上一行输入以减少重复读取，连续两次定向测量没有稳定提速，已撤回；CVI 改用幂次长度环和位掩码索引仍慢于 TA-Lib，已撤回。CVI 长序列改为走现有 EMA + ROC 路径后，大输入复测提速且 golden parity 通过，已保留；用阈值倒置后重新构建并完成 603 项门禁。VORTEX 精确周期环候选通过 golden，但三轮公开接口计时与旧实现重叠、没有稳定提速，已撤回。另将公共 `obv_into` 改为直接调用 caller-buffer 内核，避免先分配整条 `Array1` 再复制；新增 Rust 回归用例通过，但这不会改变当前测量的分配式 `obv` 门禁行。

## 2026-11-28 更新

远端 `origin/main` 已刷新且与本地 `main` 同步。原始 v0.6.0 基线 201 个函数 × 1K/100K/1M 共 603 项，API 错误和 parity 失败均为 0，几何平均 speedup 为 1.874×，有 20 项慢于 TA-Lib；逐项数值见 [原始机器报告](reports/talib-all-current-gate-2026-11-28.json)。

HMA 短序列优化后又运行了完整门禁：603 项覆盖完整，API 错误和 parity 失败仍为 0，几何平均 speedup 为 1.888×。HMA 在 1K/100K/1M 分别为 1.184×/1.099×/1.069×，不再是慢项；本轮 22 项慢于 TA-Lib（1K 为 0，100K 为 12，1M 为 10），受临界项目计时波动影响，另有 DONCHIAN、OBV、SUB 进入慢项。慢项逐项数值见 [HMA 优化后完整机器报告](reports/talib-all-current-gate-2026-11-28-hma.json)。

NVI/PVI 的 AVX2 NaN 预扫描实验虽通过编译，但定向 TA-Lib 比较更慢：候选四项速度比分别约 0.74×、0.91×、0.81×、0.83×；基线三轮测量中 NVI@100K 稳定约 0.79×，PVI@100K 约 0.96×，NVI@1M 约 0.90×，PVI@1M 约 0.80–0.98×。因此该候选已撤回，正式记录仍以无候选改动的完整 603 项报告为准。

完整 Rust release 回归（含兼容性报告写入）为 **4,303 passed / 0 failed / 9 ignored**，其中文档测试 243 passed / 6 ignored；格式与差异空白检查通过。Python 绑定完整回归最近一次为 **177 passed**。这些回归通过不改变发布判断：严格性能门禁未过；WQ101/GTJA191 的逐项数值金标也未完成，v0.7.0 尚未打包发布。

### 2026-11-28 追加的优化实验

所有候选均在 TA-Lib Python/C 0.8.1、Windows x64 上测量；未获重复计时支持的变更已从源码撤回，不能计入完整门禁结果。HMA 与 NVI/PVI 保留变更单独列出；保留它们不代表全量严格门禁已通过。

- MAX/MIN 的 AVX2 Van Herk 扫描通过标量参考精度测试，但 Python 基准在 100K 上分别约 0.60×/0.61×、1M 上约 0.89×/0.89×，慢于原路径，已撤回。
- 将 MAX/MIN 30 日路径改为缓存极值索引后，精度检查通过，但在 100K 上约 0.12×/0.09×、1M 上约 0.23×/0.20×；该输入分布触发频繁窗口重扫，已撤回。
- 将 MAX/MIN 30 日路径改为栈内固定容量单调队列后，TA-Lib parity 通过，但 100K 约 0.44×/0.43×、1M 约 0.72×/0.69×，仍明显慢于 Van Herk，已撤回。
- 将 WAD 的 AVX2 前缀扫描启用下限从 500K 提至 2M 后，1M 标量路径五轮中位耗时约 2,096 µs，原 AVX2 路径约 1,895 µs；候选未提速，已恢复原阈值。
- 将 WAD AVX2 前缀扫描下限从 500K 降至 50K，试图改善 100K 慢项。五轮独立交替进程中，100K 候选中位 speedup 仅 0.52×，原 500K 下限为 0.89×；1M 分别为 0.94×/0.95×，均通过 parity。候选明确更慢，源码已恢复 500K；逐轮数据见[阈值实验报告](reports/wad-threshold-2026-11-28.json)。
- VORTEX 的 AVX2 合并项扫描及轻量 NaN 守卫通过精度回归，但定向测量仅约 0.85×–0.94×（100K/1M），未胜过原实现，已撤回。
- HMA 短序列快路把有限值/溢出界检查并入逐项计算，使用 `MaybeUninit` 在发现异常值时安全丢弃部分结果并回退既有实现。与 materialized HMA 的 4,096 点结果逐位相同；NaN 与超界值 fallback 回归也逐位通过。HMA@1K 的五轮速度比从基线 0.91×–0.93× 提升到 1.16×–1.19×；100K/1M 本轮单次复测分别为 1.08×/1.14×，尚待完整 603 项门禁确认。该短序列优化已保留。
- PVT 累加循环的四路展开保留原有逐项计算顺序且常规回归通过，但五轮 PVT@100K 比原路径慢约 3%，@1M 也略慢，已撤回。
- NVI/PVI 的有限值递推循环四路展开保持每行递推与 NaN fallback 次序，20 项 Rust 回归和定向 TA-Lib parity 通过。五轮 PVI@100K 中位耗时由约 100 µs 降至 86 µs（约 0.86×→1.00×），PVI@1M 由约 1.95 ms 降至 1.60 ms（约 0.77×→0.99×）；NVI 仅小幅变快且仍慢于 TA-Lib。该统一循环展开已保留，HMA 优化后的新完整门禁尚待复跑。

- NVI/PVI 将条件更新改为位掩码选择，试图减少随机成交量变动带来的分支误预测。定向公开 Python API 复测显示候选在 100K 下仅为 TA-Lib 的 0.22×/0.27×，1M 下为 0.36×/0.40×，数值 parity 通过但性能大幅退化；该实现已撤回，源码继续使用有条件的比率乘法路径。原始复测保存在[位掩码候选报告](reports/nvi-pvi-branchless-candidate-2026-11-28.json)。

- SUPERTREND 的 Wilder ATR 更新另试用了 `f64::mul_add` 与 TA-Lib 同系数表达式。公开 API parity 通过，但新 wheel 在 100K / 1M 的速度比分别为 0.56× / 0.80×，低于已接纳路径的 0.84× / 1.39×；候选已撤回。实测保存在[候选报告](reports/supertrend-fma-candidate-2026-11-28.json)。

- CDLINNECK 将滚动均值 warm-up 移出主循环后 parity 通过，但 100K / 1M 仅为 0.84× / 1.01×，没有超过现有路径的 0.86× / 1.07×；该候选已撤回。逐项数据见[候选报告](reports/cdlinneck-candidate-2026-11-28.json)。

上述数据说明按理论复杂度或少量微基准选择算法不够；MAX/MIN、WAD、VORTEX 仍应以 TA-Lib 公共 API 同机端到端测量验收。HMA 短序列改动已纳入 HMA 优化后完整报告；未获重复计时支持的实验已从源码撤回。

本轮之后保留的 NVI/PVI 四路展开候选也已完成完整 603 项门禁，见 [NVI/PVI 候选机器报告](reports/talib-all-current-gate-2026-11-28-nvi-pvi.json)。覆盖 603/603、API 错误 0、parity 失败 0、几何平均 1.888×，但严格逐项门禁仍有 19 项慢（100K 为 9 项、1M 为 10 项；1K 为 0 项），所以不能发布。慢项为：100K 的 VORTEX、ADR、CVI、NVI、WAD、MAX、MIN、CDLINNECK、CDLTASUKIGAP；1M 的 MOM、VORTEX、ER、CMOU、NVI、PVI、PVT、WAD、COPPOCK、ULTOSC。HMA 在本轮三个长度均快于 TA-Lib；NVI/PVI 四路展开在 focused 测量下对 PVI@100K 有明显改善，但全量单轮结果仍显示 NVI@100K/1M 和 PVI@1M 慢，须将公开 API 的重复配对中位数作为下一步候选验收，不得把四路展开描述为已解决量价递推性能。

其后接纳的 PVT AVX2 四项运算快路通过 Infinity / NaN 定向回归，五轮公开 API 配对基准均保持 parity 且显著改善 PVT@100K / @1M。新 wheel 的完整门禁覆盖 603/603，API 错误 0、parity 失败 0、几何平均 1.890×，但 23 项仍慢（1K/100K/1M 分别为 1/13/9）；PVT 已从慢项中移除。慢项逐项列表及单行测量见 [PVT AVX2 完整报告](reports/talib-all-current-gate-2026-11-28-pvt-avx2.json)。因此性能优化仍未达到严格发布门槛。

随后保留的 VORTEX 无环滚动路径消除了三路周期环缓冲读写。五轮交替进程的公开 API 中位 speedup 从 0.920× 提至 0.969×（100K），从 0.916× 提至 0.925×（1M），parity 全通过；两个规模仍低于 TA-Lib。对应的全量 603 项门禁为 0 API 错误、0 parity 失败、几何平均 1.886×，21 项仍慢（1K/100K/1M 为 0/12/9），详见 [VORTEX 无环全量报告](reports/talib-all-current-gate-2026-11-28-vortex-no-ring.json) 和[五轮配对报告](reports/vortex-no-ring-repeat-2026-11-28.json)。

撤回无稳定收益的 TRANGE 和 CVI 阈值候选后，当前源码重建 wheel 再跑完整严格门禁：603 项覆盖、0 API 错误、0 parity 失败、几何平均 1.890×；22 项慢（1K/100K/1M 为 1/11/10）。机器结果见[源码重建完整报告](reports/talib-all-current-gate-2026-11-28-vortex-no-ring-source.json)。这轮的单次严格慢项如下；speedup 定义为 TA-Lib / Finkit，低于 1 表示 Finkit 慢：

| 长度 | 慢项（speedup） |
|---:|---|
| 1K | MINMAX (0.950×) |
| 100K | VORTEX (0.929×), CVI (0.825×), NVI (0.864×), WAD (0.900×), LINEARREG_SLOPE (0.997×), MAX (0.900×), MIN (0.949×), STOCHF (0.993×), CDLDOJISTAR (0.923×), CDLINNECK (0.866×), CDLTASUKIGAP (0.989×) |
| 1M | MOM (0.989×), VORTEX (0.827×), ER (0.962×), ADR (0.985×), AO (0.944×), NVI (0.917×), PVI (0.969×), WAD (0.955×), MAX (0.987×), ULTOSC (0.955×) |

五轮独立进程重点复测覆盖 18 个函数和 100K/1M 两档，无 API 错误或 parity 失败。多轮稳定落后的主要组为：CVI@100K (median 0.537×, 0/5 轮达标)、CDLINNECK@100K (0.869×, 0/5)、WAD@100K (0.886×, 0/5)、NVI@100K (0.890×, 0/5)、MAX/MIN@100K (0.931×/0.932×, 均 0/5)、VORTEX@100K/1M (0.915×/0.920×, 1/5 与 0/5)、NVI@1M (0.928×, 0/5)、WAD@1M (0.946×, 1/5)、PVI@1M (0.957×, 0/5) 和 ER@1M (0.972×, 0/5)。完整逐轮记录见[慢项聚焦复测报告](reports/talib-current-slow-focus-repeated-2026-11-28.json)。单次全量报告中的其他临界项多数在五轮中位数下快于 TA-Lib，应列为负载敏感项，而不是宣称稳定回归。

TRANGE 输出缓冲曾尝试从清零分配改为未初始化分配，以避免随后由内核完整覆盖时的重复写入。release Rust 定向回归 6 项通过；TA-Lib parity 在 1K/100K/1M 与五轮独立交替进程复测均通过。但 candidate / baseline 的五轮中位延迟接近且方向不一致：100K 分别 30.04 / 29.90 µs，1M 分别 1,281.09 / 1,268.71 µs；由于没有可重复的净收益，该改动已撤回。原始配对数据见 [TRANGE 未初始化输出实验](reports/trange-uninit-repeat-2026-11-28.json)。

CVI 另试将 EMA/ROC 融合路径延伸到 500K 输入，以处理 100K 单轮门禁中严重回退。五轮公开 API 对照的候选/基线中位 speedup 为 0.939× / 0.932×（100K），1.144× / 1.160×（1M）；100K 仍未快于 TA-Lib，候选对照受基线轮次的高波动影响，且长序列略慢，因此没有清晰、可复现的净收益，500K 阈值已撤回。所有观测 parity 通过，候选汇总见 [CVI 中长度融合阈值实验](reports/cvi-midrange-candidate-2026-11-28.json) 与[五轮配对结果](reports/cvi-midrange-repeat-2026-11-28.json)。

CVI@100K 的五个交替独立进程复测中，HMA 阶段构建的扩展速度比范围为 0.56–1.49×、中位数 0.93×；NVI/PVI 候选阶段范围为 0.50–0.93×、中位数 0.58×；10 轮 parity 全通过。与最新整库测量 0.667× 一样，候选阶段数据显示 CVI 慢于 TA-Lib，但两个阶段的波动很大，无法把阶段间差异明确归因于算法变更还是构建/机器负载。原始值见 [CVI 重复门禁记录](reports/cvi-100k-repeated-2026-11-28.json)；完整报告仍保留作发布门禁证据，下一步应在固定构建和机器负载条件下复测。

NVI 试过 AVX2 跳过连续四条无更新行，并在 32K–250K 范围保留阈值。定向 parity 逐位通过；五轮公开 API 中，宽范围候选的 NVI@100K median speedup 从 0.885× 提至 0.955×，但 NVI@1M 从 0.922× 降至 0.881×。收窄阈值后，NVI@100K 仅从 0.890× 提至 0.924×，仍慢于 TA-Lib；1K/1M 无稳定收益。PVI@100K/1M 变化接近噪声。由于收益只覆盖一个规模且未解决严格门槛，全部 AVX2 跳块代码已撤回。原始结果见[全长度候选](reports/nvi-avx2-unchanged-block-candidate-2026-11-28.json)和[收窄阈值候选](reports/nvi-avx2-threshold-candidate-2026-11-28.json)。

2026-11-28 又加入 VORTEX 的 AVX2 短周期路径：四条输入项并行生成，逐项累加顺序保持不变，并通过 `period - 1` 栈环缓存已计算的离窗项。release 定向测试覆盖周期 2/14/31/32、NaN 与无穷值，和标量递推逐位一致。五轮交替独立进程公开 API 对照中，100K 的中位 speedup 为 1.090×，无环基线为 0.948×；1M 分别为 1.072× 和 0.931×，parity 失败 0。完整候选门禁覆盖 603 项，API 错误 0、parity 失败 0、几何平均 1.898×，但仍有 20 项慢（1K/100K/1M 为 0/10/10）；VORTEX 在三个长度均快于 TA-Lib。机器报告见 [AVX2 候选全量门禁](reports/talib-all-current-gate-2026-11-28-vortex-avx2-candidate.json)、[五轮配对基准](reports/vortex-avx2-repeat-2026-11-28.json) 和 [慢项五轮复测](reports/talib-current-slow-focus-repeated-2026-11-28-windows.json)。该基准运行于 Windows 11 / AMD x86_64，不能代替其他目标硬件的发布矩阵。

候选五轮慢项复测显示，稳定落后项为 CDLINNECK@100K (0.862×)、MAX/MIN@100K (0.934×/0.930×)、NVI@100K/1M (0.891×/0.904×)、WAD@100K (0.873×) 与 PVI@1M (0.964×)。ER@1M、ULTOSC@1M、WAD@1M 的中位数也低于 1，但跨轮波动明显；CVI@100K 单轮跨度最大，应继续在固定负载下复测。完整汇总见[候选慢项五轮报告](reports/talib-current-slow-focus-repeated-2026-11-28-windows.json)。

对全量报告慢项名单的五轮独立进程聚焦复测覆盖 16 个函数、100K/1M 两档（共 160 个观测），parity/API 错误均为 0；每轮报告慢项数为 15–18。中位数显示 100K 的 CDLINNECK（0.87×）、NVI（0.88×）、WAD（0.88×）、MAX/MIN（各约 0.94×）持续落后；1M 的 VORTEX（0.90×）、NVI（0.93×）、PVI/PVT/WAD（约 0.96×）持续落后。CVI@100K 波动范围仍很大，单独列为不稳定项。全部样本和每项五轮中位数见[聚焦复测报告](reports/talib-slow-focus-repeated-2026-11-28.json)。

### 2026-11-28 CDLINNECK 环缓存候选全量复测

对 CDLINNECK 的五日实体/振幅滚动状态加入固定小环缓存后，带真实信号及 NaN 的定向 release parity 用例通过。五轮交替独立进程公开 API 配对测量中，100K 中位 latency 从 190.53 µs 降到 188.54 µs（TA-Lib / Finkit 从 0.862× 到 0.874×，仍未达标）；1M 从 1,875.26 µs 降到 1,869.00 µs，五轮均快于 TA-Lib。环缓存的长度阈值已扩展至 32K 以上并保留。逐轮数值见[配对报告](reports/cdlinneck-ring-repeat-2026-11-28.json)。

该源码构建的最新完整严格门禁覆盖 603/603 项，API 错误 0、parity 失败 0，几何平均 1.877×，仍有 20 项慢于 TA-Lib（1K/100K/1M 为 0/11/9）。完整数据见[最新机器报告](reports/talib-all-current-gate-2026-11-28-vortex-avx2-inneck-ring-candidate.json)。本轮单次慢项是：100K 的 DONCHIAN (0.954×)、SUPERTREND (0.934×)、CVI (0.580×)、NVI (0.907×)、WAD (0.879×)、MAX (0.944×)、MIN (0.936×)、ULTOSC (0.974×)、CDLHOMINGPIGEON (0.889×)、CDLINNECK (0.871×)、CDLTASUKIGAP (0.992×)；1M 的 OBV (0.995×)、ER (0.949×)、NVI (0.881×)、PVI (0.971×)、WAD (0.962×)、HA (0.811×)、MAX (0.917×)、STOCHRSI (0.844×)、ULTOSC (0.956×)。多个临界项随负载跨过 1.0，后续验收应同时保留完整门禁与交替多轮配对报告。

### 2026-11-28 STOCHRSI 单调队列候选复测

STOCHRSI 在 RSI 滚动极值阶段改用栈内定长索引环单调队列；更长窗口使用同一算法的堆环，候选环保持最多 `window` 项，NaN 不入队且相等极值保留较新的位置。窗口 1/5/32/33、重复极值、NaN 的 release 用例通过。五轮独立进程交替基准中，候选中位 TA-Lib/Finkit speedup 为 1K 1.14×、100K 1.77×、1M 1.14×；候选相对配对基线更快分别为 5/5、5/5、4/5 轮，API 错误和 parity 失败均为 0。逐轮数据见[配对报告](reports/stochrsi-monotonic-ring-repeat-2026-11-28.json)。

使用该 wheel 重跑 201 函数 × 3 长度的全量门禁后，覆盖 603/603，API 错误 0、parity 失败 0，几何平均 speedup 1.890×；严格慢项降至 19（1K/100K/1M 为 0/12/7）。完整记录见[STOCHRSI 候选全量机器报告](reports/talib-all-current-gate-2026-11-28-vortex-avx2-inneck-ring-stochrsi-queue-candidate.json)。当前单次慢项为：100K 的 SUPERTREND (0.821×)、ADR (0.999×)、CVI (0.606×)、NVI (0.896×)、WAD (0.879×)、HA (0.990×)、MAX (0.928×)、MIN (0.927×)、ULTOSC (0.854×)、CDLINNECK (0.878×)、CDLTAKURI (0.855×)、CDLTASUKIGAP (0.990×)；1M 的 MOM (0.964×)、OBV (0.729×)、NVI (0.920×)、PVI (0.827×)、WAD (0.926×)、MIN (0.996×)、ULTOSC (0.961×)。与前次名单重排明显，须依五轮复测区分稳定慢项和负载敏感项。

为当前 15 个单轮慢项名称做 100K/1M 五轮独立进程聚焦复测，共 150 个观测，API/parity 错误均为 0；逐轮数据见[最新慢项聚焦报告](reports/talib-current-slow-focus-repeated-2026-11-28-stochrsi-queue.json)。其中稳定慢项中位数为 CDLINNECK@100K 0.87×、WAD@100K 0.89×、NVI@100K 0.89×、MAX@100K 0.92×、PVI@1M 0.94×、ULTOSC@1M 0.96×；以上均为 0/5 轮达到 TA-Lib。CVI@100K 中位数 0.50×，但 Finkit 单轮耗时在 284–863 µs 间变化，速度比 0.47–1.40×，优先排查进程/线程调度和时钟波动后再据此改算法。NVI@1M 中位 0.91×、WAD@1M 中位 0.93×，各 1/5 达标；CDLTASUKIGAP@100K 中位 0.99×、0/5 达标。相反，SUPERTREND 虽在完整门禁单轮为 0.82×，本轮聚焦中位 1.26×、5/5 达标，应列作负载敏感观测。后续统一优化顺序为：先复现/解释 CVI@100K 方差，再处理稳定量价递推与滚动极值，接着处理 ULTOSC/CDLINNECK；完整门禁新出现但未复测的项先做重复基准，不先改算法。

## 完成定义

1. 全量 TA-Lib 门禁 201 × 3 项全部严格快于 TA-Lib，且 parity 零失败、API 覆盖完整。
2. 核心公式门禁所有公式/指标逐项逐规模快于 TA-Lib，parity 零失败。
3. Alpha158/360 和 FactorLibrary 的固定 Qlib 参考列序、NaN 掩码、数值误差全部通过，记录 cold/warm 延迟、吞吐和峰值内存。
4. `cargo fmt --all -- --check`、release 构建和 Python benchmark 脚本检查通过。

## 实施状态

| 阶段 | 状态 |
| --- | --- |
| P0 基线和逐项门禁 | 已完成：TA-Lib 0.8.1，603 项覆盖；0 错误、0 parity 失败；保存逐项机器可读结果 |
| P1 固定开销 | 部分落地：短/长数组数学并行阈值、递推/多输出直接写入及部分滚动快路已实现；全量基准仍有小数组慢项和临界计时回退 |
| P2 多阶段公式融合 | 部分落地：HMA 输入 WMA 共扫、ULTOSC/VORTEX 滚动状态复用、CMF/CVI 减少中间数组；STOCHRSI、AVGDEV 等仍慢，融合后须按逐项门禁继续迭代 |
| P3 递推量价指标 | 已实施：NVI/PVI 简化有限值价格比率及前值缓存；WAD 对 65,536 行以上输入用 AVX2 并行算 delta、保持标量累加顺序；WAD@1M 五轮均快于 TA-Lib，NVI 与 WAD@100K 仍有慢观测 |
| P4 蜡烛图与数学变换 | 部分落地：Doji Star 滚动状态、HA 直接写输出和数学并行阈值已改；HA、SUPERTREND 和部分数学函数仍慢 |
| P5 多因子共同子表达式 | 已落地：Alpha158 按窗口分为有界批次、其他库按 32 列分块；与逐因子结果 parity 一致，Alpha158 三种规模均有实测改善；已完成 15 组特征/因子库冷/热延迟和峰值 RSS 记录；WQ/GTJA 逐项金标及论文级语义验证待补 |
| 最终严格门禁 | 当前未通过：最新完整候选门禁有 94/603 项单次观测慢于 TA-Lib（1K/100K/1M 为 74/13/7），API/parity 错误为 0，几何平均 1.776×；见[全量门禁](reports/talib-all-current-gate-2026-11-28-matching-low-threshold.json)。Python 绑定回归 177 项通过；Rust release 全量测试结果待收尾后补记。WQ101/GTJA191 逐式独立金标仍未完成，新版本未制作。 |

截至 2026-11-28，当前候选仍有 94/603 项慢于 TA-Lib，不能将平均分视为达标。后续须针对剩余函数建立固定环境微基准/剖析，再逐项提交快路，并以同一严格门禁验收。对 TA-Lib 基准未覆盖的 Alpha158/360，需补独立 Qlib 参考值；WQ/GTJA 等复合因子没有逐因子同构的 TA-Lib 对手项，应按固定数据面板记录数值参考、延迟、吞吐和内存。WQ101 与 GTJA191 权利状态仍未确认，来源声明不替代许可；异议移除流程按维护者要求写入声明。

ER 输出缓冲从全数组 NaN 初始化改为只填充预热前缀、后续结果直接写入未初始化缓冲。20 次公开 API 观测均 parity 通过；ER@100K 中位耗时由 114.58 µs 降至 96.95 µs，ER@1M 由 2,075.52 µs 降至 1,597.25 µs，后者从未达标改善为五轮均快于 TA-Lib；该实现保留。最新完整门禁和聚焦复测见[全量报告](reports/talib-all-current-gate-2026-11-28-nvi-pvi-er-uninit.json)和[慢项报告](reports/talib-current-slow-focus-repeated-2026-11-28-er-uninit.json)。

NVI/PVI 大数组分支掩码实验在有限输入预扫描后无分支选取更新值。4 轮配对的 NVI/PVI 100K/1M 共 16 项 API 结果 parity 全过，但候选中位 latency 是前值缓存基线的 2.82–4.70 倍，因此已撤回；当前保留前值缓存版本。数据见[配对报告](reports/nvi-pvi-branchless-repeat-2026-11-28.json)。

WAD 旧 AVX2 前缀路径在 100K/1M 的测量不稳定且不能保持同一累加顺序，替换为 AVX2 计算四项增量、按原顺序标量累加。五轮交替公开 API 配对中，100K 中位耗时从 72.41 降到 64.06 µs（11.5%），1M 从 1,896.14 降到 1,618.17 µs（14.7%）；两档五轮候选均低于此前基线，1M 五轮均快于 TA-Lib，parity 10/10 通过。100K 中位 TA-Lib speedup 为 0.997×，尚属近临界慢项。完整配对数据见[WAD ordered SIMD 报告](reports/wad-ordered-avx2-repeat-2026-11-28.json)。新 WAD 源码全量门禁结果和当前慢项复测分别见[完整报告](reports/talib-all-current-gate-2026-11-28-wad-ordered-avx2-final.json)和[五轮聚焦报告](reports/talib-current-slow-focus-wad-ordered-2026-11-28.json)。

### 2026-11-28 STOCHRSI 源码阶段历史基线与候选复测

最终 STOCHRSI 单调队列源码以新 wheel 执行 603 项严格门禁，0 API 错误、0 parity 失败，几何平均 1.896×，慢项为 16/603（1K/100K/1M = 0/9/7）。最终全量逐项结果见[机器报告](reports/talib-all-current-gate-2026-11-28-vortex-avx2-inneck-stochrsi-queue-final.json)；针对该轮慢项名单中的 13 个名称进行五轮独立进程聚焦复测，共 130 项，0 API/parity 错误，见[最新聚焦报告](reports/talib-current-slow-focus-repeated-2026-11-28-final.json)。稳定落后组为 CDLINNECK@100K、MAX/MIN@100K、NVI@100K/1M、WAD@100K/1M 与 ULTOSC@1M；BBANDS@100K 与 CVI@1M 五轮均快于 TA-Lib，CVI@100K 中位 0.875×且测量跨度 0.499–1.478×，需要在固定负载下继续归因。

WAD AVX2 计算原先仅在 500K 以上输入启用；将门槛下调至 65,536 的五轮交替公共 API 试验使 WAD@100K 中位 latency 从 73.44 µs 增至 120.32 µs，中位 speedup 从 0.87× 降至 0.52×，故撤回。1M 两版本执行相同 SIMD 路径；候选未展示可归因的提速。全 20 个观测 API/parity 错误为 0，数据见[阈值试验报告](reports/wad-avx2-threshold-repeat-2026-11-28.json)。源码阈值恢复为 500K。

MAX/MIN 对 30 日窗口另试 65,536–499,999 长度走缓存索引核。尽管五轮 API/parity 全部通过，100K 五轮中位 latency 分别为 MAX 564 µs、MIN 698 µs，当前分块核基线分别为 74 µs、73 µs；性能显著下降，已撤回。1M 两边均留在当前分块路径，不将候选的轮次间差异误报为算法收益。完整对照见[MAX/MIN 缓存索引候选报告](reports/maxmin-cache-dispatch-repeat-2026-11-28.json)。

NVI/PVI 前值缓存路径以 release wheel 做五轮交替公开 API 对照，40 项无 API/parity 错误。100K 中位耗时基本持平；1M 的 NVI 从 1,427 µs 降至 1,363 µs、PVI 从 1,539 µs 降至 1,425 µs。该优化减少每次更新重复读取前一行，不改变计算顺序；保留在当前源码。完整数据见[NVI/PVI 前值缓存报告](reports/nvi-pvi-cached-previous-repeat-2026-11-28.json)。

WAD@1M 将 AVX2 启用阈值从 500K 提至 1.1M，使 1M 改用标量路径。五轮中位 latency 从 1,890 µs 升至 1,993 µs，API/parity 通过但性能退步，已撤回并恢复 500K 阈值；见[WAD 标量对照报告](reports/wad-scalar-1m-repeat-2026-11-28.json)。

## HMA period-20 fixed-state candidate (2026-12-04)

A fixed-size HMA fast path passed parity but did not beat the existing implementation in 40 alternating Windows pairs; it was reverted. See the [paired report](reports/talib-hma-period20-fixed-state-rejected-windows-paired-40-2026-12-04.md).

## RVI short-input finite-kernel route (2026-12-04)

The finite rolling-variance path now handles short RVI inputs too; 40 alternating Windows pairs improved RVI@1K by a 19.87% paired median and passed parity 40/40. The 100K/1M path is unchanged. See the [paired report](reports/talib-rvi-short-finite-kernel-paired-40-windows-2026-12-04.md). Linux installed-wheel confirmation is still required.
