# 因子与公式性能优化记录

## 本轮基准

最新复测：2026-11-30；Windows 11 x86_64、Python 3.13.13、NumPy 2.5.3、Rust release、TA-Lib Python/C 0.8.1。速度比定义为 TA-Lib 耗时 / Finkit 耗时，大于 1 表示 Finkit 更快。20 轮完整原始数据和汇总见[核心指标/公式报告](reports/talib-multiround-20-2026-11-30/release-formula-core/summary.md)及[201 个同名公开 API 报告](reports/talib-multiround-20-2026-11-30/all-current-public-overlap/summary.md)。

| 对照集 | 覆盖 | 结果 |
| --- | ---: | --- |
| 全部同名公开指标/公式 | 201 函数 × 3 个输入长度 × 20 轮 = 12,060 项 | 0 API 错误、0 parity 失败；几何平均中位 1.921817×。唯一低于 1×的案例中位数是 ULTOSC@1M（0.994607×）；不应据平均数宣称全项严格更快。 |
| 核心指标与代表公式 | 32 指标 + 8 代表公式 × 4 个长度 × 20 轮 = 3,200 项 | 0 API 错误、0 parity 失败；所有 160 个案例中位数都严格更快，几何平均中位 1.883678×。代表公式集合用于执行核心门禁，不代表 WQ101、GTJA191 或所有因子库的逐因子速度。 |

**2026-12-01 最新完整公开 API 配对门禁**：Windows 11 AMD64、Python 3.13.13、NumPy 2.5.3、TA-Lib Python/C 0.8.1。当前候选完成 201 个同名 API × 3 个规模 × 20 轮，共 12,060 观测；0 API 错误、0 parity 失败。候选在 1K/100K/1M 分别有 50/2/2 项中位数慢于 TA-Lib，逐案例几何平均速度比 1.8431×。与前一 ATR-SIMD 包装基线的 72/603 慢项及 1.30% 配对延迟变化仅作端到端对照，因为两侧扩展二进制 SHA-256 不同，不能归因于 Python 包装单项改动。严格逐项门仍未通过，v0.7.0 不发布。详见[完整比较报告](reports/talib-signature-wrapper-full-gate-paired-20-2026-12-01.md)和[机器汇总](reports/talib-signature-wrapper-full-gate-paired-20-2026-12-01/summary.json)。

**2026-12-02 定点复测**：WMA 的原生返回路径修复了先前完整门中的 WMA@1K 慢项，CUMSUM 去掉包级结果转换器后修复了 CUMSUM@1K 慢项；两项分别以 20 轮配对验证在全部相关规模快于 TA-Lib。依前述完整门逐项结果扣除这两个已复测慢项，当前预期为 52/603 慢项；完整 201 × 3 × 20 聚合门尚未对当前包装重新运行，发布仍被阻断。WMA、CUMSUM 专项见[WMA 报告](reports/talib-wma-output-allocation-paired-20-2026-12-01.md)和[CUMSUM 报告](reports/talib-cumsum-direct-paired-20-2026-12-02.md)。核心/公式门中 WMA 修复后预期为 10/160 慢项，仍有 RSI、MIDPOINT、OBV、BBANDS、MA、TRANGE、AD 等慢项，尚不能发布。

WMA 优化前的签名专用包装核心/公式 20 轮门禁覆盖 160 案例、3,200 观测，0 API 错误、0 parity 失败；当时有 11/160 项慢（1K/10K/100K/1M 为 9/1/1/0），几何平均 1.8997×。WMA 专项复测已通过，所以当前预期减为 10/160，完整核心/公式门仍需重跑确认。原始匹配二进制报告见[核心/公式报告](reports/talib-signature-wrapper-release-core-paired-20-2026-12-01.md)和[机器汇总](reports/talib-signature-wrapper-release-core-matched-paired-20-2026-12-01/summary.json)。

**后续 ATR14 专项优化（2026-12-01）**：AVX2 并行计算独立 True Range、顺序执行 Wilder FMA；公式和指标路径在 1K/100K/1M 延迟均改善 5.5%–14.5%，0 API/parity 失败。最新版 20 轮整库对照中，ATR/NATR 每个公开重叠规模都 20/20 轮快于 TA-Lib。见[ATR 专项报告](reports/talib-atr-avx2-steady-paired-20-2026-12-01.md)。

单轮全量 TA-Lib 诊断（2026-12-01，融合 MINMAX AVX2、MASSI/TSI 预热区输出初始化优化）覆盖 201 个同名 API × 3 种规模，共 603 条；无 API 错误、无数值差异，182 条本轮慢于 TA-Lib（1K/100K/1M 分别 83/41/58），几何平均 1.4043×。单轮计数受计时波动影响，只用于定位；最近一次完整 20 轮全门禁（更早候选）仍有 194/603 项慢，发布门禁须对最新源码按配对多轮中位数逐项重跑。见[最新诊断汇总](reports/talib-after-tsi-uninit-diagnostic-2026-12-01.md)、[最近完整 20 轮报告](reports/talib-current-candidate-multiround-20-2026-12-01.md)。

### Alpha 因子库

Amihud `ILLIQ_21D` / `ILLIQ_252D` 使用按证券列递推的滚动和与有效观测计数，
每个面板单元为 O(1) 更新；无效收益及非正美元成交额不会进入分子/分母。
1,000×50 面板两项整库 sweep 的 Criterion 单次基线为中位 853.72 µs、
117.13M 输出单元/秒；它没有与 TA-Lib 同构的整库基准。方法与区间见
[Amihud 面板基准](reports/amihud-panel-bench-2026-11-28.md)。

Alpha158/Alpha360 是因子矩阵，不存在与其 158/360 列完全同构的 TA-Lib 基准；使用固定列序和参考实现检查语义，再分别量单列与整库延迟。

GTJA Alpha191 当前为权利未确认的实验目录（191 项）。WorldQuant 101 公式集不包含在当前源码或发行范围中。复合公式库没有逐因子同名 TA-Lib 实现；其性能验收应采用固定输入矩阵、逐式 parity/参考语义、单因子吞吐和整库内存/耗时基线，不能用 TA-Lib 指标速度比冒充整套公式库比较。

| 工作负载 | 输入长度 | 稳定态时间 | 校验 |
| --- | ---: | ---: | --- |
| Alpha158 `evaluate_all`，分组前记录 | 1,000 / 10,000 / 100,000 | 14.28 / 148.09 / 1587.54 ms | 参考值 |
| Alpha158 有界批次执行 | 1,000 / 10,000 / 100,000 | 12.80 / 143.67 / 1411.82 ms | 158 列与逐因子路径完全一致；约快 10.4% / 3.0% / 11.1% |
| Alpha360 矩阵输出 | 1,000 / 10,000 | 0.50 / 4.95 ms | 与固定 Qlib 列序参考矩阵对齐 |

本轮因子执行路径复用了编译计划和表达式上下文，借用连续 NumPy 输入，Alpha158 按窗口后缀分成 6 个有界计划组，其他表达式库按 32 列切批，并直接写最终矩阵。批次大小受控，避免一次保留大量中间列。分组前后的 Alpha158 单列数值 parity 最大绝对误差为 0。

### 因子库冷/热延迟与峰值 RSS（2026-11-27）

`scripts/benchmark_factor_library_memory.py` 以独立子进程运行 15 组固定合成行情工作负载，逐 1 ms 采样进程 RSS。每组报告冷调用和紧随其后的热调用；RSS 增量基于输入矩阵及库对象已建立后的调用前基线，因此包含输出矩阵和执行中间内存。脚本同时核对输出因子数/字节数，并记录 Python 扩展二进制 SHA-256。此处是延迟/内存容量基线，不是论文因子数值金标，也不与 TA-Lib 整库性能作同构比较。

| 目录 / 输入 → 输出形状 | 冷 / 热 ms | 冷 / 热峰值 RSS 增量 MiB | 输出 MiB |
| --- | ---: | ---: | ---: |
| Alpha158 features，1,000×1 → 1,000×158 | 114.4 / 26.3 | 9.5 / 1.2 | 1.2 |
| Alpha158 features，10,000×1 → 10,000×158 | 253.4 / 169.3 | 21.3 / 12.1 | 12.1 |
| Alpha158 features，100,000×1 → 100,000×158 | 2,052.1 / 1,950.0 | 138.5 / 132.4 | 120.5 |
| Alpha360 features，1,000×1 → 1,000×360 | 0.6 / 0.5 | 3.1 / 2.8 | 2.7 |
| Alpha360 features，10,000×1 → 10,000×360 | 5.2 / 5.0 | 27.7 / 27.5 | 27.5 |
| Alpha360 features，100,000×1 → 100,000×360 | 68.2 / 45.1 | 274.9 / 274.7 | 274.7 |
| Alpha158 library，1,000 → 1,000×158 | 15.8 / 15.4 | 1.7 / 0.2 | 1.2 |
| Alpha158 library，10,000 → 10,000×158 | 150.9 / 153.4 | 12.6 / 12.0 | 12.1 |
| Alpha158 library，100,000 → 100,000×158 | 1,741.4 / 1,696.1 | 124.8 / 118.8 | 120.5 |
| WQ101 panel，250×16 → 250×16×101（历史候选；当前已排除） | 125.1 / 124.2 | 4.5 / 4.6 | 3.1 |
| WQ101 panel，1,000×50 → 1,000×50×101（历史候选；当前已排除） | 2,281.1 / 2,299.7 | 40.2 / 38.7 | 38.5 |
| WQ101 panel，2,000×50 → 2,000×50×101（历史候选；当前已排除） | 4,867.6 / 4,786.5 | 76.6 / 78.0 | 77.1 |
| GTJA191 panel，250×16 → 250×16×191 | 264.2 / 300.8 | 7.7 / 5.4 | 5.8 |
| GTJA191 panel，1,000×50 → 1,000×50×191 | 5,211.9 / 5,264.6 | 73.8 / 74.7 | 72.9 |
| GTJA191 panel，2,000×50 → 2,000×50×191 | 11,305.7 / 11,454.2 | 145.2 / 145.4 | 145.7 |

本表记录的是 2026-11-27 的合成面板容量测量；Python 原生扩展 SHA-256 为 `05904f73d14d77d05167b2eb490b5d1bf5c8ee3aa50ddd0c96b495730e4e7d1c`。当时工作区含未提交改动，`source_revision` 仅标识基线 HEAD，不能单独代表完整源码快照。结果只描述该 Windows x86_64 / Python 3.13.13 环境与合成输入。

GTJA Alpha191 的独立 Criterion 面板扫描：Linux x86_64 Rust release、250 个交易日 × 16 个证券、191 个公式。2026-12-01 扫描区间 101.35–111.73 ms，估算吞吐 6.84–7.54M 输出单元/秒。该数据是短合成面板测量，尚无逐公式数值金标，也没有同构 TA-Lib 因子作全库对照；不能据此宣称“全部优于 TA-Lib”。详细口径见[GTJA 性能合同与结果](gtja-alpha191.md)。

AROON/AROONOSC 常用周期使用单调索引队列；ADX/ADXR 复用倒数并合并重复项。全量基准增加逐函数、逐规模严格速度门禁；即使整体几何平均大于 1，只要存在一个慢观测就不算通过。

## 已完成的性能改动

- MASSI 两级 EMA 在 x86 FMA CPU 且至少 256 个有效后缀点时使用特化递推；20 轮配对 1K/100K/1M 降时 8.0%/21.3%/12.8%，分别 16/20、18/20、17/20 轮更快，0 parity 失败；仍慢于 TA-Lib。见[MASSI FMA 优化](reports/talib-massi-fma-optimization-2026-12-01.md)。

- TSI 的两组长/短 EMA 递推加入 FMA 特化路径（至少 256 个预热后输出点）；20 轮配对在 1K/100K/1M 分别降时 20.1%/27.2%/24.9%，每档 19/20 轮更快，0 parity 失败；当前仍慢于 TA-Lib。见[TSI FMA 优化](reports/talib-tsi-fma-optimization-2026-12-01.md)。

- EFI 的 EMA 稳态递推在 FMA CPU 上采用硬件 fused multiply-add，256 行以上启用；20 轮配对在 1K/100K/1M 分别降时 15.3%/21.0%/19.3%，对应 19/20、20/20、20/20 轮更快，0 parity 失败。100K 接近 TA-Lib，1K/1M 仍慢。见[EFI FMA 优化](reports/talib-efi-fma-optimization-2026-12-01.md)。

- ZLEMA 长稳态区启用 FMA 递推，CPU 支持时 256 个以上输出点分派到硬件 FMA；20 轮中位数在 1K 降时 16.2%（19/20 轮更快），100K/1M 分别降时 21.8%/20.4%（均 20/20 轮更快），无 parity 失败。100K 接近 TA-Lib，1K/1M 仍慢。见[ZLEMA FMA 优化](reports/talib-zlema-fma-optimization-2026-12-01.md)。

- ZLEMA 分配型 API 仅填充 NaN 预热前缀，随后逐项写入有效值；`zlema_into` 保留全缓冲区覆盖合同。20 轮配对在 1K/100K/1M 分别降时 3.9%/5.4%/16.9%，18/20、19/20、18/20 轮更快，0 parity 失败；仍慢于 TA-Lib。见[ZLEMA 预热区初始化优化](reports/talib-zlema-warmup-only-optimization-2026-12-01.md)。

- 因子计划缓存、表达式上下文复用和 NumPy 连续输入借用，减少重复准备工作与输入复制。
- Alpha158 有界分组批量求值、Alpha158/360 最终矩阵直写，减少临时列和整矩阵拷贝。
- AROON/AROONOSC 单调队列；ADX/ADXR 递推和比例因子化简。
- TSI 用未初始化输出缓冲并只填充预热前缀，热区逐项写结果或 NaN；20 轮配对在 1K/100K/1M 分别降时 4.5%/5.7%/15.8%，数值差异 0。TSI 仍慢于 TA-Lib。见[TSI 输出初始化优化报告](reports/talib-tsi-uninit-output-optimization-2026-12-01.md)。
- MASSI 用未初始化输出缓冲并只填充 NaN 预热区，避免随后被覆盖的全数组填充；20 轮配对在 1K/100K/1M 分别降时 3.4%/5.8%/16.5%，数值差异 0，MASSI 仍慢于 TA-Lib。见[MASSI 输出初始化优化报告](reports/talib-massi-uninit-output-optimization-2026-12-01.md)。
- RVI 四点加权滚动递推试验在 20 轮配对中，1M 仅降时 1.6%、11/20 轮更快，100K 持平、1K 慢 1.4%；因收益不稳定已撤回。报告见[RVI 递推拒绝记录](reports/talib-rvi-weighted-recurrence-rejected-2026-12-01.md)。
- ERI 三个输出循环融合试验在 20 轮中位基准表现为 1K 慢 0.3%、100K 慢 12.0%、1M 慢 4.3%，仅 0 parity 失败；因整体变慢已撤回。记录见[ERI 输出融合拒绝报告](reports/talib-eri-output-fusion-rejected-2026-12-01.md)。
- HMA 长序列融合路径把有限值/溢出验证并入原本的输入消费扫描，异常值时仍回退到材料化兼容路径；20 轮配对在100K/1M分别降时3.5%/8.6%，数值差异0，1K慢1.0%。见[HMA 输入验证融合报告](reports/talib-hma-fused-validation-optimization-2026-12-01.md)。
- MINMAX 30 期在 x86_64 AVX2 且长度至少 16,384 时融合最小/最大前后缀扫描，共享输入向量加载；20 轮配对在 100K/1M 分别降低 5.6%/4.7%，无数值差异。仍慢于 TA-Lib 的百万行结果，故只作为局部加速，不代表门槛通过。见[MINMAX 融合 AVX2 报告](reports/talib-minmax-fused-avx2-optimization-2026-12-01.md)。
- CVI 默认 10/10 参数在 500K 以上改用融合 AVX2 EMA/ROC 递推；1M 配对中位延迟降低 71.0%，20/20 轮更快，1.135× TA-Lib，其他周期保持拆分实现。见[CVI 长序列优化](reports/talib-cvi-fused-long-optimization-2026-12-01.md)。
- HMA 共扫双输入 WMA 状态；ULTOSC、VORTEX 复用滚动项；CMF/CVI 减少中间数组；量价递推和 HA 直接写输出缓冲；数学函数按长度切换串行/并行。
- VORTEX 短周期 AVX2 路径一次计算四条输入项，并用 `period - 1` 栈环复用离窗项；周期 2/14/31/32 和 NaN/无穷值测试对标量递推逐位一致。五轮公开 API 中位 speedup：100K 1.090×（无环基线 0.948×），1M 1.072×（基线 0.931×）；见[配对机器报告](reports/vortex-avx2-repeat-2026-11-28.json)。
- CDLINNECK 曾试用 5/10 槽滚动环缓存。五轮交替公开 API 配对中，100K 中位延迟由 192.73 增至 199.97 µs，1M 由 1,907.78 增至 2,026.74 µs，两档每轮都慢于既有滚动和实现，故撤回。该实验的分派曾误放入 Inverted Hammer 长数组入口；现已移除错误分派，并用 32,768 行两种模式的确定性信号回归测试覆盖。报告见[CDLINNECK 环缓存试验](reports/cdlinneck-ring-dispatch-repeat-2026-11-28.json)。
- STOCHRSI RSI 极值路径现对短周期使用定长栈环单调队列，窗口 1/5/32/33 的 ties/NaN 参考测试通过。五轮独立 Python 进程交替基准中，候选中位 speedup 为 1K 1.14×、100K 1.77×、1M 1.14×；与基线逐轮延迟相比，三档分别快 5/5、5/5、4/5 次，所有 TA-Lib parity 通过。配对结果见[机器报告](reports/stochrsi-monotonic-ring-repeat-2026-11-28.json)。新完整门禁中 STOCHRSI 三档均快于 TA-Lib。
- WAD 在长度不小于 65,536 时采用 AVX2 并行计算四根 bar 的增量，再按原始顺序标量累加，保证递推结果逐位相同；随后把四行热循环放入一次 AVX2 分派内。五轮候选的 100K/1M 中位速度比为 1.017×/1.311×，两档各 5/5 轮快于 TA-Lib。见[WAD ordered SIMD 五轮报告](reports/talib-wad-inline-focus-2026-11-28/summary.md)。
- CMOU 对长序列常用 14 期窗口使用 AVX2 批量滚动分母；异常值、非有限数和零变动序列保留兼容回退。五轮 100K/1M 中位速度比为 2.697×/1.617×，两档各 5/5 轮快于 TA-Lib，长序列窗口定义测试通过。见[CMOU AVX2 五轮报告](reports/talib-cmou-avx2-focus-2026-11-28/summary.md)。
- OBV 的大输入 AVX2 前缀候选五轮中位只有 0.841×，故已撤回，保留更快的融合标量路径；标量路径后续十轮聚焦中 OBV@1M 中位为 1.007×、7/10 轮快于 TA-Lib，仍是临界项。见[OBV 候选复核报告](reports/talib-final-performance-2026-11-28.md)。
- Doji Star 共享滚动状态更新骨架，并保留严格 parity 和性能基准脚本。

## 历史发布性能快照（2026-11-30；AC 优化前）

20 轮完整门禁覆盖 201 个 API × 1K/100K/1M，共 12,060 个配对观测，0 API 错误、0 parity 失败，逐案例中位数几何均值 1.921817×。唯一慢于 TA-Lib 的案例中位数为 ULTOSC@1M（0.994607×）。公式/核心集合 160 个案例全部严格快于 TA-Lib，中位几何均值 1.883678×。详情见[公式/核心 20 轮报告](reports/talib-multiround-20-2026-11-30/release-formula-core/summary.md)和[全部同名 API 20 轮报告](reports/talib-multiround-20-2026-11-30/all-current-public-overlap/summary.md)。

该快照使用 AC 专用优化之前的代码。先前五轮报告中，OBV@1M 是轻微慢项；其 AVX2 大输入候选已撤回。这个历史 20 轮报告显示该案例高于 1，慢项转为 ULTOSC@1M。性能判断以固定硬件和轮数的逐案例中位数为准，不把几何均值称为全项达标。

GTJA Alpha191 当前实验目录包含 191 项；逐式独立数值金标和执行记录仍需按当前源码复核。此前 WQ101 开发候选的执行基准仅作历史性能记录，WQ101 公式集已从当前源码和发行范围移除。GTJA191 再分发权未确认，随包声明不构成许可。v0.7.0 发布状态应以 GitHub release 和包仓库实际上传记录为准。

Alpha158/Alpha360 与 TA-Lib 的逐函数速度不可直接类比；其性能结果只适用于上述固定环境和数据规模，不能外推到所有硬件。GTJA191 以完整编号实验目录接入，权利状态未确认，见其独立声明。WorldQuant 101 公式集不在当前源码或发行范围；其历史候选性能数字仅作历史开发记录。复合因子没有与 TA-Lib 同构的整项基准，应对其中同语义的算子逐项比较，并单独量固定面板数据上的全库耗时、吞吐和峰值内存。见 [WQ101 状态说明](NOTICE-WQ101.md) 和 [GTJA191 声明](NOTICE-GTJA-ALPHA191.md)。

## 当前候选性能状态（2026-12-01；TSI、MASSI 与 MINMAX 优化后）

TSI/MASSI 输出初始化与 MINMAX 融合 AVX2 的专项 20 轮对照均通过；三项合入后的全量单轮诊断仍有 182/603 项慢于 TA-Lib（1K/100K/1M 分别为 83/41/58），单轮诊断不是正式门禁。最近一次完整 20 轮全门禁（更早候选）有 194/603 项慢。当前候选不能宣称所有 TA-Lib 可比项更快，也未达到 v0.7.0 发布门槛。最慢项见[最新诊断](reports/talib-after-tsi-uninit-diagnostic-2026-12-01.md)；完整多轮基准须对当前源码重跑。

## 最新单轮慢项定位（2026-12-01；MINMAX 并行候选）

对 201 个 TA-Lib 同名 API、1K/100K/1M 三种规模进行单轮定位，共 603 条观测：0 API 错误、0 parity 失败；184 条慢于 TA-Lib（分别 80/43/61），几何平均速度比 1.3858×。这只是慢项定位，不替代当前源码的 20 轮发布门禁。各规模最慢项见[完整诊断表](reports/talib-after-minmax-parallel-diagnostic-2026-12-01.md)及[原始 JSON](reports/talib-after-minmax-parallel-diagnostic-2026-12-01.json)。

随后对 TRANGE 输出未初始化和 Heikin-Ashi AVX2 输入检查合并分别做了 20 轮配对：两者均无 API 错误、无数值偏差，但收益未在三个规模稳定复现，候选均已撤回。详见[TRANGE 试验](reports/talib-trange-uninit-output-rejected-2026-12-01.md)和[Heikin-Ashi 试验](reports/talib-heikin-zero-guard-rejected-2026-12-01.md)。

## 最新源码单轮慢项定位（2026-12-01；ZLEMA / EFI FMA 后）

同名 TA-Lib API 全量单轮诊断覆盖 201 个函数、三种规模共 603 条观测：0 API 错误、0 parity 失败，187 条慢于 TA-Lib（1K/100K/1M：80/45/62），几何平均速度比 1.3903×。这不是当前源码多轮发布门禁；逐规模最慢项见[诊断摘要](reports/talib-after-zlema-efi-fma-diagnostic-2026-12-01.md)和[原始 JSON](reports/talib-after-zlema-efi-fma-diagnostic-2026-12-01.json)。ZLEMA、EFI 的局部 20 轮配对分别记录在[ZLEMA FMA 报告](reports/talib-zlema-fma-optimization-2026-12-01.md)和[EFI FMA 报告](reports/talib-efi-fma-optimization-2026-12-01.md)。严格逐项性能门槛仍未通过，v0.7.0 不发布。

- MACD 三条 EMA 加 FMA 特化试验的 20 轮收益不稳定（各规模仅 10/20、11/20、10/20 轮获胜），0 parity 失败；已撤回。见[MACD FMA 拒绝记录](reports/talib-macd-fma-rejected-2026-12-01.md)。

## 最新全量诊断（2026-12-01；TSI FMA 后）

当前候选 wheel 的单轮定位覆盖 603 个同名 API × 1K/100K/1M；0 API 错误、0 parity 失败，190 条慢于 TA-Lib（83/44/63），几何平均 1.3806×。因单轮计时噪声较大，这个计数只用于慢项定位，不作为回归结论或发布门禁。详见[诊断摘要](reports/talib-after-zlema-efi-tsi-fma-diagnostic-2026-12-01.md)和[原始数据](reports/talib-after-zlema-efi-tsi-fma-diagnostic-2026-12-01.json)。严格全项性能门槛仍未通过。

## 当前候选全量定位（2026-12-01；MASSI FMA 后）

对 201 个 TA-Lib 同名公开 API 在 1K/100K/1M 进行单轮定位，共 603 条：0 API 错误、0 parity 失败；184 条本轮慢于 TA-Lib（84/43/57），几何平均速度比 1.3817×。慢项和速度比见[诊断表](reports/talib-after-massi-fma-diagnostic-2026-12-01.md)、[原始 JSON](reports/talib-after-massi-fma-diagnostic-2026-12-01.json)。单轮不作发布门禁；最新源码还没有通过完整多轮逐项门禁。


## Rejected TYPPRICE trial (2026-12-01)

AVX2 division-by-3 replaced by reciprocal multiplication lowered the median by 6.4%/6.2%/3.1% at 1K/100K/1M, but the latter two sizes won only 12/20 paired rounds; 1M remained at 0.907× TA-Lib. Parity passed (0 failures), yet the gains were unstable, so the change was reverted. See [trial report](reports/talib-typprice-recip-rejected-2026-12-01.md).
