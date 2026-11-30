# Alpha 因子库完整实现计划

> 经典因子家族的扩展清单（含 OpenAP、AQR、Fama–French 与组合模型的边界）见 [经典因子库接入范围与实施路线](CLASSIC_FACTOR_LIBRARIES_2026-11.md)。

> 盘点基线：`main` 分支，v0.3.2 文档更新提交 `b61f0f8`（2026-11-26）。
> 范围：Qlib Alpha158、Qlib Alpha360、Kakushadze《101 Formulaic Alphas》及 GTJA Alpha191。
> 下文原计划记录目标范围；第 0 节持续记录实际实施、验证和授权状态。本工作区最新状态优先于后面的历史记录。

> **当前授权边界（2026-11-30）：**WorldQuant 101 公式再分发权尚未确认，故其公式源文件、公式金标和内置调用入口已从公开版本中移除；不得随源码、crate、wheel 或其他发行物分发。此前记录 WQ101 工作区实现的段落属于历史快照，不代表当前公开代码。只有取得明确书面授权并核对授权范围后，才可恢复。

> **当前权威状态（2026-11-30，本地 v0.6.0 候选 wheel）：**`main` 与当时刷新到的 `origin/main` 同步。TA-Lib 0.8.1 全部 201 个同名入口 × 1K/100K/1M 做 20 轮复测，共 12,060 个观测、0 API 错误、0 parity 失败；观察几何均值中位数 1.921817×。唯一慢于 TA-Lib 的逐项案例为 ULTOSC@1M（0.994607×，约慢 0.54%）；其余 602 项中位数均更快。32 个核心指标 + 8 条代表公式 × 4 个长度的公式/核心门禁共 3,200 个观测，0 API 错误、0 parity 失败，案例中位数全部严格更快，观察几何均值中位数 1.883678×。这 8 条代表公式不等于 WQ101/GTJA191 全目录，也不能代表 Alpha158/360 因子矩阵有同构 TA-Lib 对照。完整机器结果见[20 轮公式/核心汇总](reports/talib-multiround-20-2026-11-30/release-formula-core/summary.md)和[20 轮 201 API 汇总](reports/talib-multiround-20-2026-11-30/all-current-public-overlap/summary.md)。未达标的 ULTOSC 常量专门化候选已因复测更慢而撤回；v0.7.0 尚未创建或发布。
>
> **代码回归验证（2026-11-28）：**`cargo test -p qx-finkit --release` 全量通过（3148 个单元测试、集成测试、243 个 doctest；6 个 doctest 忽略）；Python 绑定 180 项通过；格式/差异检查及 Alpha360、GTJA 生成器检查通过。首轮测试发现 `alpha360_reference` 未登记到测试索引，已补齐后重跑通过。之后 ULTOSC 常量专门化候选测试通过，但 20 轮性能复测未获稳定收益，已撤销；最终待发布源码仍需完整回归。
> **2026-11-30 授权更新：**上述 2026-11-27 的 WQ101 发布决定已被撤回。用户明确选择在授权不明时不公开公式内容；本计划以当前授权边界为准，声明不能替代授权。

> **历史源码复跑快照（2026-11-28）：**该轮 wheel 几何平均为 1.905×，仍有 10 项单轮慢；后续本地候选结果以本文首段为准。机器明细见[严格门禁报告](reports/talib-strict-gate-latest-2026-11-28.md)。

> **历史工作区复跑快照（2026-11-28）：**该轮几何平均为 1.897×、13 项单轮慢；后续本地候选结果以本文首段为准。INNECK/MATCHINGLOW 配对优化等细节保留在[机器报告](reports/talib-all-current-gate-2026-11-28-final-candidates.json)和[蜡烛优化复测](reports/candlestick-steady-state-repeat-2026-11-28.md)。

> **2026-11-28 实测更新：**刷新 `origin/main` 后确认与本地 `main` 同步。基于已接纳的 ULTOSC 优化版本重跑 TA-Lib 0.8.1 全量门禁：201 × 3 = 603 项，0 API 错误、0 parity 失败、20 项仍慢于 TA-Lib（1K/100K/1M 为 1/11/8），几何平均 1.874×。NVI/PVI 的 AVX2 NaN 预扫描候选比基线慢，已撤回。完整数据见 [2026-11-28 全量报告](reports/talib-all-current-gate-2026-11-28.json)；严格门禁未过，因此未发布新版本。

> **2026-11-28 后续更新：**接纳 PVT AVX2 快路后再次执行完整 603 项门禁，0 API 错误、0 parity 失败、几何平均 1.890×，但 23 项仍未快于 TA-Lib（1K/100K/1M 为 1/13/9），因此 v0.7.0 仍未达到发布条件；逐项机器数据见 [PVT AVX2 报告](reports/talib-all-current-gate-2026-11-28-pvt-avx2.json)。NVI/PVI 位掩码更新实验明显变慢且已撤回，数据见[候选报告](reports/nvi-pvi-branchless-candidate-2026-11-28.json)。WQ101/GTJA191 逐式数值金标和独立参考审计仍未收口。
>
> **2026-11-28 当前复测：**接受 VORTEX 无环滚动路径后重新构建并完成 603 项门禁：0 API 错误、0 parity 失败、几何平均 speedup 1.886×；21 项仍未快于 TA-Lib（1K/100K/1M 为 0/12/9）。详细慢项见 [VORTEX 无环完整报告](reports/talib-all-current-gate-2026-11-28-vortex-no-ring.json)。五轮公开 API 交替复测中，VORTEX 候选相对旧环实现的中位 speedup 从 0.920× 提至 0.969×（100K），从 0.916× 提至 0.925×（1M），但两个规模仍未超过 TA-Lib；原始轮次见[配对报告](reports/vortex-no-ring-repeat-2026-11-28.json)。严格发布门禁仍未通过。
>
> **2026-11-28 源码重建复测：**撤回无稳定收益的 TRANGE 与 CVI 阈值实验后，使用当前源码重新构建 wheel，再跑完整 TA-Lib 门禁：603 项覆盖、0 API 错误、0 parity 失败、几何平均 1.890×，22 项慢（1K/100K/1M 为 1/11/10）。逐项数据见 [源码重建报告](reports/talib-all-current-gate-2026-11-28-vortex-no-ring-source.json)。对 18 个主要慢项做五轮独立进程复测后，稳定落后主要集中在 CVI@100K（0.537×）、CDLINNECK@100K（0.869×）、WAD@100K（0.886×）、NVI@100K（0.890×）、MAX/MIN@100K（0.931×/0.932×）、VORTEX@100K/1M（0.915×/0.920×）、NVI@1M（0.928×）、PVI@1M（0.957×）、ER@1M（0.972×）；复测原始数据见[聚焦报告](reports/talib-current-slow-focus-repeated-2026-11-28.json)。临界项以同一来源的 5 轮中位数作为优先级依据，单轮完整门禁仍保留严格 603 项门槛。

> **2026-11-28 最新 VORTEX AVX2 候选复测：**为四个价格项加入 SIMD 计算，并用 `period - 1` 小型环缓存复用离窗值；保留逐项累加顺序。周期 2/14/31/32 和 NaN/无穷输入的 release parity 测试逐位通过。五轮公开 Python API 配对测量中位 speedup：100K 为 1.090×（此前无环路径 0.948×），1M 为 1.072×（此前无环路径 0.931×），20 次 parity 全通过。候选完整门禁覆盖 603 项，0 API 错误、0 parity 失败、几何平均 1.898×，20 项仍慢（1K/100K/1M 为 0/10/10），因此尚未满足严格发布条件。全量机器结果见 [AVX2 候选报告](reports/talib-all-current-gate-2026-11-28-vortex-avx2-candidate.json)，VORTEX 配对结果见[五轮报告](reports/vortex-avx2-repeat-2026-11-28.json)，慢项复测见[Windows 慢项五轮报告](reports/talib-current-slow-focus-repeated-2026-11-28-windows.json)。

> **历史 binary SIMD 候选快照（2026-11-28）：**该候选完整门禁有 96 项慢于 TA-Lib；后续结果以本文首段为准。完整机器结果见[全量门禁](reports/talib-all-current-gate-2026-11-28-binary-simd-candidate.json)，96 项延迟见[逐项慢项明细](reports/talib-all-current-gate-2026-11-28-binary-simd-candidate-summary.md)，配对中位数见[算术 SIMD 复测](reports/binary-simd-repeat-2026-11-28.md)。
> **历史短输入极值候选复核：**将 MIN/MAX 在 1K 输入改走单调队列后，五轮公开 API 中位数变为 3.835–4.236 µs，约为原路径的 2.94–3.04 倍；此候选已撤回。数据见[短输入极值复测](reports/extrema-short-input-candidate-2026-11-28.md)。

> **2026-11-28 CDLINNECK 环缓存候选复核：**此前的环缓存候选在五轮同 API 配对中每轮都慢于原滚动和路径：100K 中位 192.73→199.97 µs，1M 1,907.78→2,026.74 µs，已撤回并移除未使用的环实现，机器报告见[配对结果](reports/cdlinneck-ring-dispatch-repeat-2026-11-28.json)。本次分派审计还发现旧分支误挂到 Inverted Hammer 的大数组入口，已修正，并补 32,768 行真信号测试覆盖两个形态。CDLINNECK 仍是稳定慢项，后续以滚动和路径继续优化。

> **2026-11-28 STOCHRSI 队列优化：**RSI 窗口极值换成栈环单调队列后，窗口 1/5/32/33、重复极值及 NaN 的 release 参考回归通过。五轮独立进程中候选相对基线路径 1K、100K 各 5/5 轮更快，1M 为 4/5；候选中位 TA-Lib/Finkit speedup 为 1.14×、1.77×、1.14×，parity/API 错误为 0。完整门禁覆盖 603 项且 parity/API 错误为 0，慢项从 20 降为 19（1K/100K/1M 为 0/12/7），几何平均 1.890×；未满足逐项门槛。数据见[配对报告](reports/stochrsi-monotonic-ring-repeat-2026-11-28.json)和[全量门禁报告](reports/talib-all-current-gate-2026-11-28-vortex-avx2-inneck-ring-stochrsi-queue-candidate.json)。

> **历史源码复跑快照（2026-11-28）：**该轮 wheel 几何平均为 1.905×，仍有 10 项单轮慢；后续本地候选结果以本文首段为准。机器明细见[严格门禁报告](reports/talib-strict-gate-latest-2026-11-28.md)。
> **2026-11-28 确切源码复核：**刷新远端后 `main` 与 `origin/main` 同步；以当前未提交工作区构建 release wheel，在 TA-Lib Python/C 0.8.1、NumPy 2.5.3 下做两个 603 项完整复跑，均为 0 API 错误、0 parity 失败，几何均值分别 1.687× / 1.672×。严格慢项数为 103 / 95（1K/100K/1M 分别 75/12/16、77/14/4），短输入及 1M 名单跨轮变化明显。作为同机参照，PyPI 已发布 v0.6.0 wheel 的一次完整运行为 128 项慢（84/24/20），几何均值 1.627×。本轮改动总体有收益，但不满足“603 项全规模全部更快”要求；原始结果见[当前源码复跑 1](reports/talib-all-current-gate-2026-11-28-exact-source.json)、[当前源码复跑 2](reports/talib-all-current-gate-2026-11-28-exact-source-r2.json)及[v0.6.0 基线](reports/talib-all-v060-baseline-2026-11-28.json)。这些非交替成组的独立全量运行用于识别差异，不替代对稳定慢项的多轮配对验收。
>
> **2026-11-28 当前慢项聚焦复测：**针对 28 个全量名单候选函数在 100K/1M 做五个独立进程复测，共 280 个计时项，0 API/parity 错误。100K 稳定慢项中位数包括 CVI 0.566×、CDLMATCHINGLOW 0.801×、MAX 0.851×、NVI 0.866×、CDLINNECK 0.888×、MIN 0.903×；CDLTASUKIGAP 为 0.998×、2/5 轮达标。1M 仍有临界项：MAX 0.938×、ULTOSC 0.982×、OBV 0.993×、PVI 0.992×。完整中位数、轮间范围与每轮达标数见[当前源码慢项聚焦汇总](reports/talib-current-focus-exact-source-summary-2026-11-28.json)及[五轮原始结果](reports/talib-current-focus-exact-source-r1-2026-11-28.json)。

> **2026-11-28 STOCHRSI 门禁的历史慢项排序（随后已更新）：**当时对 15 个函数做 100K/1M 五轮独立进程聚焦复测，共 150 项。此轮数据见[历史聚焦报告](reports/talib-current-slow-focus-repeated-2026-11-28-stochrsi-queue.json)；当前数据以上一段“最终源码状态”为准。

## 0. 当前执行状态（截至 2026-11-28）

- **Alpha158**：现有 158 个公式库保持不变；新增 Rust `FeatureMatrix` 有序矩阵入口、Python `feature_set("alpha158")` 和 CLI `features alpha158`，沿用 Qlib 表达式顺序。
- **Alpha360**：新增 360 列实现与相同三种调用面；按 Qlib 字段组顺序、滞后、归一化及 NaN 预热定义实现。Rust 单元测试、Python 绑定编译、隔离环境 Python 调用测试和 CLI 集成测试通过。
- **WorldQuant 101**：公式内容和公式金标不纳入当前公开源码或发行物；没有内置 `worldquant101` 目录。用户仍可通过自定义表达式库执行其有权使用的公式。待明确再分发授权后再评估恢复计划。
- **GTJA Alpha191（本工作区）**：新增 `factor_library("gtja_alpha191")`，按来源编号建立目录并接入 Rust/Python 面板 API；当前公开可用 185/191 项，6 项因与权利未确认的独立公式目录重合而暂缓；补充 `RET`、成交额/VWAP、基准字段及 `HD/LD/TR/DTM/DBM/SEQUENCE` 派生输入，以及 TSRANK、rolling regression、SUMIF、FILTER 等面板算子。单预测变量 `REGBETA` 使用滚动充分统计量，将每股每窗重复回归降为 O(1) 更新。权益审查前的 191 项目录与合成面板执行测试曾通过；当前公开目录为 185 项，需按此范围重跑；已有 250×16 Rust 基准中位数为 128.22 ms。新增 Python 固定工作负载基线覆盖 250×16、1,000×50、2,000×50，最大面板在权益审查前对 191 项目录测得冷/热调用约 11.31/11.45 s；当前 185 项需重新测量，输出约 145.7 MiB；计时与峰值 RSS 见 [性能记录](factor-formula-performance.md)。Alpha28/30/36/143/165/166/183 的扫描歧义在清单中标注了修订口径。官方 DolphinDB 文档已核对横截面 `RANK/TSRANK` 百分位、`SMA` 平滑参数及 `SUMAC` 解释；其公开 `191_data.zip` 仅含原始 `datatest.csv`（无逐因子期望输出），因此不能直接充当数值金标。逐公式数值金标和独立参考输出仍待完成。权利状态未确认，见 [GTJA Alpha191 声明](NOTICE-GTJA-ALPHA191.md)。
- **经典资产定价模型（本工作区）**：新增独立 Rust/Python `factor_model(...)` 接口，提供 Fama–French 3/5/6、Carhart 4、Hou–Xue–Zhang q/q⁵、Stambaugh–Yuan 4、Fung–Hsieh 7 的规范因子列顺序和 OLS 暴露拟合；`fit_factor_exposures(...)` 支持调用者自定义/授权因子列。OpenAP 可选上游连接器、French/AQR 本地文件读取器已接入；官方数据自动获取、组合再构造与各源数据使用条款仍待实现/审核。
- **版本与发布**：`v0.3.2` 已从提交 `3c11bac7` 发布；`v0.4.0` 已从提交 `dde6b19d` 发布；`v0.5.0` 已从提交 `4a5dd6397cdb1b98229efdfb29e5f5d5840493c4` 发布；`v0.6.0` 已从提交 `58e1d7692a8e19c616f7f5b500622ed47f5552bf` 发布。v0.5.0 的同提交 7 项发布门禁与 5 个 tag 工作流均通过；GitHub Release 有 28 个资产，三个校验清单的 25 个条目均与资产 SHA-256 匹配；`qx-finkit 0.5.0` 已在 crates.io 和 PyPI 上架，PyPI 提供四个平台 wheel。v0.6.0 的具体变更见下方发布记录。
- **v0.4.0 交付**：新增 `FactorPanel` 行优先 `time × symbols` 输入/输出；同一表达式内滚动算子沿证券列计算，横截面 rank / scale / neutralize 沿日期计算，并补 `RETURNS`、`ADV{d}` 派生。Rust、Python 二维数组、CLI `factor-panel` 和版本化 `factor.panel.v1` JSON 入口已发布，不含新增 WQ 公式文本。
- **v0.5.0 交付**：新增运行时用户表达式库入口及 CLI JSON manifest 入口，表达式由调用者提供、不写入 Finkit 内置 WQ 目录或发行包。Rust、Python 和 CLI 的实现已通过本地构建检查及同提交发布 CI，并已随 v0.5.0 发布。
- **WQ 来源和权利状态**：论文称 WorldQuant 保留相关权利。用户确认目前没有可确认的再分发授权，并要求暂不公开公式；公式表、金标与内置 API 已从当前公开分支的版本树移除。详见[权利状态说明](NOTICE-WQ101.md)。
- **其他经典库候选**：GTJA Alpha191 已接入本地实验库并建立面板运行/性能基线，逐式数值审计仍待完成。Fama–French 3/5/6、Carhart 4、Hou–Xue–Zhang q4/q5、Stambaugh–Yuan 4、Fung–Hsieh 7 的规范列和 OLS 暴露拟合已接入；官方数据获取与组合重建仍需 source-specific 数据和口径。OpenAP 上游连接器与 French/AQR 本地数据读取器也已接入，后续固定发布版本和 schema，不把这些组合收益模型塞入单证券 `FactorLibrary`。更多家族与接入边界见[经典因子库路线](CLASSIC_FACTOR_LIBRARIES_2026-11.md)。
- **Amihud 流动性特征（本轮新增）**：内置 `factor_library("amihud")`，提供面板版 `ILLIQ_21D` 与 `ILLIQ_252D`，采用 `mean(abs(return) / dollar_volume)`，returns 口径为简单小数收益。无效收益和非正成交额不进入均值，窗口要求完整交易日跨度；成交额可由 `amount`/`dollar_volume` 输入或 `vwap/close × volume` 派生。252 日滚动值不等同于论文年度样本均值。Rust release Criterion 固定 1,000×50 两因子 sweep 为 853.72 µs 中位数、117.13M 输出单元/秒；这不是与 TA-Lib 比较。基准记录见[`Amihud 面板基准`](reports/amihud-panel-bench-2026-11-28.md)。Pástor–Stambaugh 因子仍待单独实施。
- **本轮回归结果**：`cargo test -p qx-finkit` 全部通过（包括文档测试 243 通过、6 忽略）；Python 绑定测试在 TA-Lib 0.8.1 环境下 180 项通过。默认 Python 环境 TA-Lib 版本缺少 5 个参考 API，因此完整绑定套件改在锁定环境执行；没有将环境缺失误报为实现失败。
- **性能现状（最新本地候选 wheel）**：TA-Lib Python/C 0.8.1 下，201 个匹配 API × 1K/100K/1M 做五轮完整复测，共 3,015 项；0 API 错误、0 parity 失败，每案例中位数的几何平均 1.92375×。五轮中位数唯一未超过 1×的是 OBV@1M（0.99968×），后续十轮聚焦中位数 1.00731×，仍是临界项。WAD 100K/1M 五轮中位 1.017×/1.311×，CMOU 为 2.697×/1.617×，均 5/5 轮快于 TA-Lib。最新完整数据见[性能最终复核](reports/talib-final-performance-2026-11-28.md)。Alpha158/360 没有同构的 TA-Lib 整库基准；WQ/GTJA 复合公式也不能拿单个 TA-Lib 指标冒充等价比较。必须分开验收：同语义算子逐项对比 TA-Lib，复合因子比较参考值、执行时间、吞吐和内存。平均 speedup 不作为逐项达标的替代。
- **历史验证记录**：v0.4.0 发布前面板 Rust、CLI、FFI JSON、Python 与所选 Rust 工作区检查通过（242 项通过、6 项忽略）。v0.5.0 的格式和核心/CLI/Python 绑定构建检查通过；CI、文档、wheel、TA-Lib wheel 门禁、多语言发布、多平台构建和竞争基准均在发布提交上通过，release checklist 记录了仓库及校验和核验结果。
- **剩余门槛**：完成 GTJA191 逐项独立数值金标和语义审计；Alpha360 的 61×360 固定表达式夹具已逐格通过，仍需从 Qlib 运行时导出可追溯参考。WorldQuant 101 的公开实现保持暂停，直到再分发授权明确。TA-Lib 严格性能门禁和全部回归通过前不打 tag、不发布。
- **本工作区验收边界**：Alpha158/360、GTJA191、Amihud 与组合模型/数据适配按其来源逐项验收。WQ101 暂不包含公式或内置 API；通用自定义表达式接口不等于内置论文库。
> **历史代码核对快照：**已刷新且无新增提交的 `origin/main` 与本地 `main` 同步，保留此前用户要求的 TA-Lib 优化改动。WQ API 可查询 101 项目录，GTJA API 可查询 191 项目录；生成器检查均通过，Rust/Python 调用及 CLI 面板入口已接入。该轮 binary SIMD 候选有 96 个观测未达逐项速度目标；完整 JSON 和逐规模慢项表见[历史性能记录](factor-formula-performance.md)及[慢项明细](reports/talib-all-current-gate-2026-11-28-binary-simd-candidate-summary.md)。WQ101/GTJA191 的逐项独立数值金标尚未完成。

### 经典因子库候选及实施优先级

| 候选 | 类型 / 价值 | 参考源 | 实施建议 / 门槛 |
|---|---|---|---|
| Qlib Alpha158 / Alpha360 | 单股价量特征矩阵，已有实现 | Microsoft Qlib loader/handler | 不重复造定义；优先做跨列共享计算、内存/延迟门禁和语义兼容。 |
| WorldQuant 101 | 公式型短周期 alpha，跨证券排名和分组中性 | Kakushadze 论文 Appendix A/B | 授权未确认；公开源码、内置 API 与发行物不含公式内容。取得明确书面授权后再制定恢复方案。 |
| GTJA Alpha191 | A 股短周期价量公式，本工作区当前公开 185/191 项实验目录，6 项与权利未确认的独立公式目录重合而暂缓 | 国泰君安《基于短周期价量特征的多因子选股体系》；DolphinDB 用于字段/口径交叉核对 | 本地 `gtja_alpha191` 全部采用面板入口；权益审查前的 191 项合成面板逐项执行检查、250×16 Rust 基准和 250×16 / 1,000×50 / 2,000×50 Python 延迟与峰值 RSS 基准已完成；公开 185 项目录尚需重跑。逐条参考数值核验、明确复权/VWAP/成交额/基准口径及同语义算子对照仍待完成。再分发授权未确认；详见 `NOTICE-GTJA-ALPHA191.md`。 |
| Fama–French 3/5、Carhart 4 | 组合收益因子模型，用于资产定价解释和风险暴露估计 | Ken French Data Library；Carhart (1997) | 独立的组合构造/时间序列回归模块，不归入单股 `FactorLibrary`。需要市场、无风险收益、规模、账面权益、盈利、投资、动量与组合形成规则。 |
| Hou–Xue–Zhang q / q⁵ | 市场、规模、投资、盈利及扩展预期增长组合因子 | Global-q technical documentation / paper | 独立模型模块；需要基本面点时数据与严格形成日/滞后规则，不可用技术指标近似。先复现官方因子数据，再做因子构建。 |
| Open Source Asset Pricing signals | 数百个学术横截面异常信号与复现数据 | Open Source Asset Pricing | 第三优先研究连接器。逐信号登记论文、字段、形成方法、样本、数据使用条款；先固定独立参考数据，再筛选适合 Rust 的 signal 实现。 |

因子类库包括特征矩阵、单股/横截面信号及组合收益模型。当前公开版本提供 Alpha158/360、GTJA191、Amihud 与组合模型接口；WorldQuant 101 仅列为授权后的候选目录，不含公式文本或内置调用入口。

### 还能接入的经典库及“全部”的边界

“全部因子”没有稳定的有限清单：新论文会持续增加信号，研究因子的定义还可能随数据源、样本筛选、财务报告可见日、复权和组合形成规则变化。项目可以承诺实现一个版本化、来源明确的有限目录；不能声称穷尽全部学术因子，也不能把不完整输入下的公式结果描述为论文复现。

可接入的经典家族包括 Qlib Alpha158/360、GTJA Alpha191、OpenAP 学术信号、Fama–French/Carhart/q/q⁵/Stambaugh–Yuan 模型和 AQR 组合数据。WorldQuant 101 需要先明确书面再分发授权，之后才可评估公开实现。不同对象的输出和输入契约不同，必须分别验证；全球文献集合没有可承诺穷尽的固定边界。

| 因子集 | 典型内容 | 可对接形式 | 主要前置条件 |
|---|---|---|---|
| Qlib Alpha158 / Alpha360、GTJA Alpha191；WorldQuant 101 授权后再评估 | 价量特征、短周期公式或横截面信号 | `feature_set(...)` / `factor_library(...).evaluate_panel(...)` | 当前公开代码不包含 WorldQuant 101 公式目录；只有明确书面授权后，才恢复实现、金标和内置 API。 |
| Open Source Cross-Sectional Asset Pricing（OpenAP） | 论文最初报告 319 项特征；2026.10 官方数据版本列出 212 predictors、114 placebos，数据至 2025-12，采用 CRSP CIZ | 已接入 `openap_source()`：通过可选的上游 OpenAP Python 客户端按 release/revision 获取信号目录、公司特征和组合收益；不复制上游代码或数据 | 官方数据集标注 CC BY 4.0；上游下载客户端 GPL-2.0。两者许可分开披露，Finkit 不打包依赖或数据。公式从 WRDS 重建、全历史再构造与本地缓存索引仍未实现。 |
| Jensen–Kelly–Pedersen Global Factor Data（JKP） | 153 个特征、13 个主题、93 个国家及持续扩展的数据目录 | Python `load_jkp_dataset()` 已读取调用者下载的因子收益、组合收益、行业及 WRDS 派生表，并附带数据类型、来源、revision/as-of 与许可元数据；不下载或打包数据 | 公开预计算组合数据为 CC BY-NC 4.0；stock-level/firm-characteristic 派生数据需符合用户的 WRDS/vendor 条款。在线目录发现、固定上游 schema 清单和本地组合重算仍未实现。 |
| Fama–French 3/5、Carhart 4、行业/风格组合 | 市场、规模、价值、盈利、投资、动量等组合收益序列及参考组合 | 独立 `factor_model` / 数据集接口，提供官方序列加载、组合收益构造和滚动暴露回归 | Ken French 数据库提供因子、组合排序和历史版本；自行构造仍需证券收益、风险无风险利率、会计字段、断点和形成规则。 |
| Hou–Xue–Zhang q / q⁵ | 市场、规模、投资、盈利，以及 q⁵ 的预期增长因子和基准组合 | 独立资产定价模型/组合构造模块，不并入 `FactorLibrary` 单股公式语义 | 需严格复现 CRSP/Compustat 样本筛选、会计时点和季度/年度形成规则；官方数据与技术说明可作版本化金标。 |
| Stambaugh–Yuan Mispricing | 市场、规模和由 11 类异常特征聚合而成的 mispricing 组合因子 | `factor_model` 中的已发布因子数据适配 + 可选的组合再构造 | 再构造需要论文指定的异常信号、排序聚类、断点及点时基本面/收益数据；不能只用因子名称代替实现。 |
| AQR 学术因子数据 | QMJ、BAB、HML Devil、Value and Momentum Everywhere、Time-Series Momentum 等研究组合 | 版本化数据集连接器与因子暴露回归；逐个数据集尊重其下载和使用条款 | 不同数据集的市场、频率和更新日期不同；先保存原始文件版本、下载日期、来源和数据页条款。 |
| Fung–Hsieh 7 因子 | 对冲基金收益基准：股票市场/规模、利率/信用利差，以及债券、外汇、商品趋势策略因子 | 独立 `factor_model` 和可选上游数据连接器；不作为证券横截面 alpha | 需固定上游系列、发布日期、回报单位与月度时间戳；模型系数可随时间变化，静态 OLS 只提供基线。 |
| DGTW 特征匹配基准 | 市值、账面市值比、过去收益三重排序形成的 125 个基准组合及选股/择时归因 | 组合收益数据集和持仓绩效归因接口 | 需要点时持仓和证券特征、年度断点/组合形成规则及再平衡收益；没有这些输入时只读取用户提供的基准收益。 |
| Pástor–Stambaugh / Amihud 流动性 | 市场流动性风险因子、个股价格冲击/非流动性信号 | Amihud `factor_library("amihud")` 已实现；Pástor–Stambaugh 市场因子仍未实现 | Pástor–Stambaugh 市场因子需要日收益、美元成交量和市场聚合的创新估计；Amihud 需要收益与美元成交额。字段频率和停牌/零成交处理必须写入版本定义。 |
| Barra / MSCI 等商业风险模型 | 行业、国家、风格因子暴露与协方差/特异风险模型 | 支持读取用户合法取得的暴露、收益和风险矩阵；由用户数据驱动分析 | 模型定义和数据受商业许可控制。未取得授权时只提供通用矩阵/回归接口，不复制专有暴露、参数或模型数据。 |

因此建议把统一体验分成三个对象，而不是强行归并为一类：`feature_set` 产生单证券特征矩阵；`factor_library` 计算价量与横截面因子面板；`factor_model` 加载或构造组合因子收益并估计资产暴露。所有目录共用注册、查询、版本和来源元数据，但明确区分因子输出、投资组合收益和风险暴露。

`factor_model` 的规范目录与拟合 API 已落地，并新增 `fit_factor_exposures()` 作为调用者自定义/商业授权因子名的通用 OLS 入口；当前目录包括 Fama–French、Carhart、q/q⁵、Stambaugh–Yuan、Fung–Hsieh 7。该接口只估计收益对调用者提供因子序列的暴露，不重现 Barra 等商业模型或做完整风险分解。OpenAP 有可选上游客户端适配；Ken French/AQR 已提供用户本地 CSV/ZIP、Excel、Parquet、Feather 读取入口及来源/as-of 元数据，不自动下载或调整单位。因子模型的日历对齐、官方文件校验、缓存清单、q/SY/Fung–Hsieh 组合重构仍未实现。Ken French 从 2025-01 起以 CRSP CIZ 生成美国研究收益；AQR 各数据集按自身更新频率维护。French CIZ 与 AQR 原始/更新系列必须保留各自口径和版本。

**可扩展的经典目录范围：**除当前 Alpha158/360、WQ101、GTJA191、FF3/5/6、Carhart4、q4/q5、SY4、OpenAP 与 AQR 文件适配外，下一批可锁定版本接入 French 数据库的地理市场因子与 6/25/32 组合、短/长期反转及动量组合，AQR 的 BAB、QMJ、HML Devil、Value and Momentum Everywhere、Time-Series Momentum 数据集，Fung–Hsieh 7 因子系列，DGTW 特征匹配基准，以及 Pástor–Stambaugh/Amihud 流动性信号。French 官方目录包含不同市场/频率的因子、组合和断点历史；AQR 官方目录持续增加/更新研究组合，因此 connector 必须固定原始文件、版本、单位与方法，而不能把一个文件读取器标作全部实现。DGTW 等组合重建依赖点时证券/会计数据与复现规则。商业 Barra/MSCI 仅开放用户自有、合法取得的数据输入接口。研究文献不断扩张，`all` 的验收边界只能是此处登记且版本锁定的目录，不能声称穷尽所有已发表因子。

每个新增条目需携带：来源论文/代码和版本、许可状态、输入字段及点时可用约定、样本和市场范围、公式或构造步骤、预热/缺失/tie 语义、数值金标、性能基准，以及 `implemented / data-required / rights-review / ambiguous` 状态。优先顺序为：先完成现有 Alpha158/360、WQ101、GTJA191 的语义与性能门；并行补齐 `factor_model` 的 French/q/AQR 本地文件解析和滚动暴露分析；随后按锁定版本从最小可复现信号集扩展到 OpenAP 完整 319 项目录；最后评估商业模型的用户数据适配。不能承诺“一次实现所有文献因子”，可以承诺逐包扩大并让用户通过统一 API 直接调用可用条目。
- **v0.6.0 已发布**（2026-11-26 UTC）：tag `v0.6.0` 指向提交 `58e1d7692a8e19c616f7f5b500622ed47f5552bf`。本版为调用者自有表达式增加论文式条件表达式 `? :`、`SIGNEDPOWER`、标量窗口 `MIN` / `MAX`、样本滚动 `STDDEV` 和点分字段名兼容；没有加入或扩展 WorldQuant 公式内容。GitHub Release 含 28 个资产（含四个平台 Python wheel、Rust crate、CLI、原生安装包、多语言包及三份校验清单）；`qx-finkit 0.6.0` 已发布到 crates.io 和 PyPI。
- **v0.6.0 发布核验**：提交 `58e1d769` 的 CI、Docs Check、Python wheels、TA-Lib wheel gate、多语言跨平台、多语言发布、竞争基准及 release-readiness 聚合均通过。tag 触发的 crate、wheel、安装包、多语言资产与跨平台工作流均通过；安装包上传在 GitHub Release 创建后重跑成功。
## 1. 目标与结论

让用户通过稳定、可发现的接口直接计算已纳入公开版本的 Alpha158 / Alpha360、GTJA Alpha191、Amihud 与组合模型；每个结果可追溯到来源及输入、数值语义、缺失值、输出顺序和适用范围。WorldQuant 101 公式在再分发授权未确认期间不公开。

各库的计算对象并不相同：Alpha158 是 158 列工程特征，Alpha360 是过去 60 个交易日的 360 维原始价量输入，GTJA Alpha191 是公式化 alpha 面板，因子模型输出组合收益暴露。统一目录和调用体验，但保留各自的面板、字段和数值语义。

## 2. 初始基线代码盘点（v0.3.2，提交 `0eb584d1`）

| 库 | v0.3.2 基线状态 | 基线调用与缺口 |
|---|---|---|
| Alpha158 | **已实现 158/158**。代码含 Qlib 默认表达式，`core/tests/alpha158_parity.rs` 对照 Qlib 生成的数值金标。 | Rust `factors::builtin::factor_library("alpha158")` 和 Python `finkit.factor_library("alpha158")` 可直接调用；Python 支持单因子和整库计算。尚需将有序矩阵输出、统一目录元数据和文档契约补齐。 |
| Alpha360 | **未实现为内置库**。当前内置目录只注册 `alpha158`、`worldquant101`。 | 通用特征工程组件已存在，但未找到 Qlib Alpha360 的 360 列定义、专用入口或相应金标。Qlib 定义为 CLOSE、OPEN、HIGH、LOW、VWAP、VOLUME 六组、每组最近 60 日，按当前 close / volume 归一化。 |
| WorldQuant 101 | **部分实现，且现有来源清单与论文不一致**。当前接口公开 17 条可单序列计算表达式；本地金标含 71 条公式、54 条标记为横截面算子阻塞，并把 30 个编号标作“保留”。 | Rust/Python 可通过 `factor_library("worldquant101")` 直接取得这 17 条。论文附录实际列出 Alpha#1 至 Alpha#101（含当前被标成保留的 Alpha#10、Alpha#25 等），因此“71 条公式 + 30 个保留编号”不能作为完整论文口径。当前 WQ 库的单序列表达式也不能替代需要横截面排名或分组中性的定义。 |

当前核心已有 `CrossSectionView`、按日期运行的横截面因子原语，以及公式/因子的横截面 JSON 合同；这些接口每次处理一行横截面，尚不等于在同一个表达式计划中同时正确处理“沿时间轴的滚动计算 + 沿资产轴的横截面计算”。WorldQuant 需要后者。

**授权门槛更新（2026-11-30）：**原论文说明相关公式和代码权利归属；项目尚未确认再分发授权。此前“实验性发布并在异议后移除”的方案已撤回。当前公开实现不包含公式内容；取得明确书面授权后再核对授权范围、署名和发布条件。Alpha360 / Alpha158 与通用计算内核仍需保留来源及许可核对。

## 3. 交付范围

### 纳入首期

1. Alpha158：保留现有 158 个表达式和 Qlib 数值语义，补稳定的批量矩阵输出、元数据与统一文档。
2. Alpha360：新增 360 列特征集，精确复现 Qlib 字段、顺序、60 日回看、归一化和预热缺失行为。
3. WorldQuant 101：暂停公开实现与公式目录。只有取得明确书面再分发授权后，才重新评估公式覆盖、逐式语义金标和发布计划；权利声明不能代替授权。
4. 首批直接调用表面：Rust 核心、Python 包、CLI；为需要语言中立传输的调用增加版本化 JSON 合同，便于后续 Node、C、Go、Java、.NET 等绑定复用。
5. 提供按名称查询、枚举、描述、依赖检查、单项计算和批量计算。目录需区分“因子库”与“特征集”。

### 不纳入首期

- 行情下载、数据清洗服务、证券池维护、回测、交易和组合构建。
- 自动推出未被上述三套来源定义的“相似因子”。新增因子家族（如其他券商研报或平台库）须单独确认来源、口径和许可后再纳入。
- 把 Alpha360 的 360 维特征误称为 360 个独立的公式化 alpha。

## 4. 用户接口设计

延续现有可调用入口，并区分一维因子输出与二维特征输出：

```python
import finkit as ta

alpha158 = ta.factor_library("alpha158")
alpha_values = alpha158.evaluate_all(
    open=open_, high=high, low=low, close=close,
    volume=volume, vwap=vwap,
)

alpha360 = ta.feature_set("alpha360")
features = alpha360.evaluate(
    open=open_, high=high, low=low, close=close,
    volume=volume, vwap=vwap,
)  # shape: (time, 360)

custom = ta.factor_library_from_expressions(
    "research-pack",
    {"momentum": "CLOSE / REF(CLOSE, 5) - 1"},
)
panel_values = custom.evaluate_panel_all(timestamps, symbols, fields)
```

接口要求：

- 保持 `factor_library("alpha158")` 和现有单序列 WQ 调用兼容；给 Alpha360 增加明确的 `feature_set("alpha360")` 入口。提供 `available_factor_libraries()`、`available_feature_sets()` 和统一目录查询。
- Alpha360 / Alpha158 返回有稳定列顺序和列名的 `FeatureMatrix` 或等价矩阵对象。保留源定义的列顺序，不依赖哈希映射顺序。
- WQ 的已发布内置库只包含允许公开的条目；取得授权后再补齐完整内置目录。面板 `evaluate_panel` 接收有序时间戳、证券代码及每个输入字段的 `time × symbols` 数值矩阵；用户提供的表达式清单可在进程内作为临时库批量调用，不自动写入内置目录。
- WQ 的因子元数据至少包括来源编号、表达式、输入字段、所需算子、所需分类字段、最小预热长度、可用性状态及缺失原因。缺数据不应被静默跳过或用近似算子代替。
- 批量调用默认报告可计算项与不可计算项；单因子调用在必需输入缺失时返回指明字段/日期轴/分类字段的错误。
- FFI JSON 合同版本化，输出明确声明轴顺序、名称顺序和 NaN/null 约定；Python 的 NumPy 矩阵应遵循相同契约。
- CLI 提供库目录命令和 CSV 批量计算入口；面板数据至少支持 `timestamp,symbol,open,high,low,close,volume,vwap`，可选 dollar volume、cap 及多套分类列。

## 5. 数值和输入语义

### Alpha360

- 固定分组顺序为 CLOSE、OPEN、HIGH、LOW、VWAP、VOLUME，每组包含滞后 59 至 1 日及当日，共 60 列，合计 360 列。
- 价格组用各日价格除以当日 close；成交量组按 Qlib 定义除以当日 volume 加 `1e-12`。保留零分母处理，不擅自换成填充或裁剪。
- 历史不足 60 个观测时，明确规定并对齐 Qlib 的 Ref / 缺失值语义；缺失日不得跨停牌日或无数据日意外前移填补。
- 仅输出特征。Qlib handler 的未来收益标签属于监督目标，不并入 Alpha360 特征矩阵。

### Alpha158

- 冻结现有 Qlib 默认 158 条表达式、字段顺序、窗口 `[5, 10, 20, 30, 60]` 和 `+1e-12` 等细节。
- 继续以现有 Qlib 金标验证表达式数值；批量矩阵列顺序固定为 Qlib 定义顺序。若 Python 现有 `names()` 返回字典排序，新增矩阵接口不得沿用该排序来推断特征列序。

### WorldQuant 101

- 以论文 Appendix A 的 101 个公式为公式编号和语义基线；Qlib 转录、其他项目实现用于交叉核对，不用于覆盖原论文中已定义的公式。
- 按论文定义区分 `rank`（同一日期、跨证券排名）与 `ts_rank`（同一证券、跨历史时间排名）；保留 ties、NaN、无效输入、预热区间和除零处理的显式策略。禁止把 `rank` 替换为滚动 `RANK_PCT`。
- 支持二维 `time × symbols` 执行：时间序列滚动、滞后、相关、协方差、乘积、线性衰减、argmax/argmin 与横截面 rank / scale / 分组中性化可以在表达式中组合。
- 按论文把非整数回看长度向下取整；不要四舍五入。确认现有算子在最小长度、并列极值及预热行为上是否一致。
- 输入字段除 OHLCV / returns / VWAP 外，还需 `cap`、`adv{d}` 和分类字段。论文将 `adv{d}` 定义为过去 d 日平均美元成交额；若从 close × volume 推导，必须记录价格复权和成交量口径，并允许用户直接提供 dollar volume。`indneutralize` 可能需要 sector、industry、subindustry 多种分组；分组缺失时给出逐因子状态。
- 不把论文中的历史收益、生产表现或回测结论当作实现正确性的证据；本项目交付是公式计算，不承诺收益或策略表现。

## 6. 分阶段开发计划与状态

估时为单人投入的工程日，仅用于排序和容量规划；不包括授权等待、外部数据接入、跨平台发布等待。

| 阶段 | 内容 | 预计投入 | 验收门槛 / 依赖 | 当前状态 |
|---|---|---:|---|---|
| P0 来源、范围与许可门 | 核对已纳入库的来源与发行范围；WorldQuant 101 保持授权审查状态，不存放或发布公式表。 | 持续 + 外部审核时间 | 所有公开 ID 与实际 API 一致；未确认许可的内容不进入源码、文档公式样例或发行物。 | Alpha158/360、GTJA191 与组合数据按各自来源验收；WorldQuant 101 暂停公开。 |
| P1 库目录与数据契约 | 定义 `factor_library`、`feature_set` 目录项、元数据结构、稳定输出顺序、面板和特征矩阵输入输出契约。复用现有 `FeatureMatrix`、`CrossSectionView`、FactorGraph / Formula 编译计划，先做能力差距分析。 | 2–4 天 | Rust 和 Python 能枚举库、查看描述与依赖；时间戳/证券轴错位、重复证券及输入长度不一致均报错；JSON 合同明确版本与 shape。 | 内置库、特征集与面板合同已在 v0.4.0 发布；v0.5.0 增加了调用者自带表达式入口，目录枚举和依赖元数据仍按验收目标补齐。 |
| P2 Alpha360 特征集 | 新增 360 条 Qlib 特征定义及批量执行；优先复用 Formula/FeatureEngine 的预编译与共享执行计划，避免 360 次重复解析。 | 2–4 天 | 列数、列名和列序为 360 项；若干边界行情上与 Qlib `Alpha360DL.get_feature_config()` 输出一致；预热、零成交量、零/缺失 close 行为锁定。 | 已在 v0.3.2 发布并有 Qlib 对照验证。 |
| P3 面板因子执行内核 | 将输入作为 `time × symbols` 对齐矩阵；实现/接通二维时间算子与按日期横截面算子，支持同一 AST 内跨轴组合；补 dollar volume、cap 与多分组绑定。 | 5–10 天 | 时间算子沿时间轴执行、rank/scale/neutralize 沿资产轴执行；合成小面板可手算核对；缺失证券和分组不改变其他证券的轴位置；没有单序列 API 的静默语义变更。 | 基础面板内核已在 v0.4.0 发布；论文通用算子别名和点分分组字段语法已在 v0.6.0 发布；本分支公开 GTJA 185 项目录；WQ101 目录已从公开源码和发行包移除。 |
| P4 WorldQuant 101（授权后） | 只有明确书面授权后，才评估是否重建论文目录、记录输入依赖与轴语义。 | 授权审核时间另计 | 授权覆盖源码、测试夹具、发行物及目标地区；之后再定义覆盖和逐项验证门槛。 | 当前暂停；公开源码不含公式目录或内置调用入口。 |
| P4G GTJA Alpha191 | 按原研报编号建立公开目录、依赖/算子清单及面板接口；补齐回归、递归 SELF、过滤求和等公式算子，排除与未授权语料重合的条目。 | 4–8 天 | 所有可公开条目逐项可运行；benchmark/amount/vwap 输入可查询；扫描歧义、预热、NaN、并列排名与基准字段差异均记录；与独立实现按输入口径逐项对照。 | 185 项公开目录、API、字段派生和主要算子已接入；原 191 项合成面板检查和 250×16 基准是排除重合条目前的历史数据，当前范围需重新运行。逐项数值金标、更多规模/内存基准和同语义 TA-Lib 对照仍待完成。 |
| P5 用户调用面 | 扩展 Rust/Python API；补 CLI 目录、单因子、批量和 CSV 面板入口；按既有 FFI 模式维护 JSON 合同及示例。 | 3–6 天 | 用户不需自建 AST；名字、单序列/面板要求与输入形状可查询；Rust/Python/CLI 行为一致。 | Rust/Python 已枚举公式库并提供面板执行；经典模型的 7 项规范和 OLS 暴露拟合已提供 Rust/Python 入口。官方数据 connector、CLI/JSON 合同和安装包端到端用例仍待完成。 |
| P6 金标、完整性和性能门 | Alpha158 延用 Qlib numeric golden；Alpha360 增加 Qlib 特征金标；GTJA 使用独立数值样例与语义审计；授权后的其他目录另立门禁。 | 3–6 天 | 所有差异逐项记录；分开报告覆盖率和完整数据可计算率；基准不引入未来数据；回归现有入口。 | Alpha158/360 与 GTJA 的既有测试/面板性能记录可作为起点；Alpha360 Qlib 运行时导出参考与 GTJA 逐式独立金标仍待完成。WorldQuant 101 保持暂停。 |
| P7 发布和文档 | 更新 Rust/Python/CLI/API 文档、示例、生成 API 文档和变更日志；检查 crates/wheels/npm/跨平台构建与许可声明。 | 2–4 天 | 计划纳入的特征/因子库在各目标发行包内可发现；安装后的示例可运行；发行物附权利状态声明；严格 TA-Lib 门禁通过。 | 本计划的新版本尚未发布：五轮完整门禁中 OBV@1M 中位为 0.99968×，十轮聚焦中位为 1.00731×，仍属临界表现；Alpha360 的 Qlib 独立运行时参考未完成；WQ/GTJA 逐式数值金标及 GTJA 差异裁决未完成。数据见[最终性能复核](reports/talib-final-performance-2026-11-28.md)。Alpha158/360、GTJA 当前可用目录、Amihud 与 FF/Carhart/q/SY/Fung–Hsieh 规范调用入口已接入；WQ101 暂缓；French/AQR 文件读取已接入，官方下载、组合重构和其余目录扩充仍在计划中。v0.6.0 已发布记录见上文。 |

粗略总量：**24–47 个工程日**，其中面板执行、来源核验、公式歧义审计和许可审查是不确定性最大的项目。P2 Alpha360 可和 P0/P1 并行；P3 是 WQ/GTJA 全面面板执行的前置条件；P5 和 P6 应等 API 与核心数值语义稳定后收口。

## 7. 预计改动位置

以下是实施时优先检查的现有入口；若 P1 发现边界不合适，应先修订架构方案再落代码：

- 内置注册与编译：`core/src/factors/builtin.rs`、`core/src/factors/builtin/alpha158.rs`、`core/src/factors/builtin/gtja_alpha191.rs`。
- 组合收益模型：`core/src/factor_models.rs`、`ffi/python-binding/src/factor_model.rs`；后续增加版本化数据 connector，不把回报数据和证券因子公式混在一个目录。
- 单序列 / 横截面能力：`core/src/factors.rs`、`core/src/formula/ops/cross_sectional.rs`、`core/src/data_contract.rs`、`core/src/factor_graph.rs`、`core/src/formula/`。
- 特征矩阵：`core/src/features/`，优先复用 `FeatureMatrix` 与已有 FeatureEngine。
- Python 直接调用：`ffi/python-binding/src/factor_library.rs`、`ffi/python-binding/src/lib.rs`、`ffi/python-binding/finkit/__init__.pyi`。
- 语言中立执行合同：`ffi/ffi-common/src/factor.rs`、对应 schema/contract fixtures；再由 Node、C、Go、Java、.NET 等已有薄绑定接入。
- CLI：`cli/src/main.rs`、`docs/cli.md`。
- 数值基线及生成器：`core/tests/alpha158_parity.rs`、`tests/golden/alpha158/`、`tests/golden/gtja_alpha191/`、`scripts/gen_gtja_alpha191.py`。
- API 与使用说明：`docs/api-reference.md`、`docs/python.md`、`docs/api-reference-zh.md`、`docs/features.md`、README。

## 8. 质量验收清单

本轮 Alpha158 / Alpha360 已交付项与完整 WQ101 目标分开验收：

- [x] Alpha158 批量矩阵 API 可从 Rust、Python、CLI 调用，158 列顺序沿用已有 Qlib 表达式顺序，并复用现有数值金标。
- [x] Alpha360 输出 360 列，Qlib 字段顺序、滞后、归一化、NaN 预热在 Rust/Python/CLI 接口间一致。
- [x] 已发布并验证 v0.3.2 的 crates.io、PyPI、GitHub Release 和跨平台工件。
- [ ] WQ101：公开源码和发行包不包含公式目录；仅在取得明确书面再分发授权后重新评估。
- [x] 通用面板执行内核：同一表达式组合按时间滚动和按日期横截面算子；Rust、Python、CLI 和 `factor.panel.v1` JSON 入口已实现，测试验证轴顺序及缺失输入行为。
- [x] v0.4.0：通用面板接口已发布；GitHub Release、crates.io、PyPI、28 个工件及发布工作流已核验。本版不加入新的 WorldQuant 公式文本。
- [x] v0.5.0：Rust/Python 用户表达式库及 CLI JSON manifest 已发布；同提交发布门禁、crates.io、PyPI 四平台 wheel、GitHub Release 28 个工件和三个 checksum 清单均已核验。本版不包含完整 WorldQuant 公式文本。

以下 WQ101 项目仅在取得明确书面再分发授权后进入后续验收：

- [ ] WQ：对具备完整输入的 101 项均通过面板数值验证；现阶段已补足目录和调用面；完整逐项数值金标及面板性能基准仍未完成。
- [ ] 横截面轴：所有 WQ `rank` 在日期内跨证券排名；`ts_*` 在证券内跨日期运算；包含 ties、NaN、空组、单证券和停牌间隙测试。
- [ ] 输入契约：OHLCV、VWAP、returns、dollar volume / `adv{d}`、cap 和每类 `IndClass` 的映射与缺失报告明确。
- [ ] API：Rust、Python、CLI 具有一行获取库/特征集并计算的示例；名字、依赖和 shape 可查询；批量与单项调用不静默丢因子。
- [ ] 跨语言：JSON 合同版本化、轴顺序确定、null 语义固定；绑定不复制公式、不分叉数值实现。
- [x] 许可披露决策：WQ101 未获明确授权，公式内容不进入本分支公开源码或发行物；GTJA 状态与排除项见 [GTJA191 声明](NOTICE-GTJA-ALPHA191.md)。声明不构成授权。
- [ ] 研究边界：功能只计算特征/因子值；不声称已实现论文收益、实盘能力或回测。

## 9. 来源

- Kakushadze, Z. (2015), *101 Formulaic Alphas*, arXiv:1601.00991：论文 Appendix A 列出 101 个编号、算子定义和输入数据；Appendix B 说明公式/代码权利归属。 [论文页面](https://arxiv.org/abs/1601.00991) · [PDF](https://arxiv.org/pdf/1601.00991)
- Microsoft Qlib `qlib/contrib/data/loader.py`：Alpha360DL、Alpha158DL 字段表达式与顺序。 [源文件](https://github.com/microsoft/qlib/blob/main/qlib/contrib/data/loader.py)
- Microsoft Qlib `qlib/contrib/data/handler.py`：Alpha360、Alpha158 handler 如何组合 feature loader 和 label。 [源文件](https://github.com/microsoft/qlib/blob/main/qlib/contrib/data/handler.py)
- 国泰君安李辰、刘富兵（2017），《基于短周期价量特征的多因子选股体系——数量化专题之九十三》：GTJA191 候选来源；此处链接为公开流传的研报 PDF 副本，须核验来源和再利用权限。 [PDF 副本](https://guorn.com/static/upload/file/3/134065454575605.pdf)
- Kenneth French Data Library：官方提供 Fama/French 三因子、五因子、动量及相关组合收益；该页注明自 2025-01 起使用 CRSP CIZ 格式生成美国研究收益，并保留历史档案，connector 必须记录所读版本。 [官方数据页](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html) · [因子构造说明](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library/f-f_factors.html)
- Carhart (1997), *On Persistence in Mutual Fund Performance*：四因子基金表现模型来源。 [DOI](https://doi.org/10.1111/j.1540-6261.1997.tb03808.x)
- Hou, Xue, Zhang, *Digesting Anomalies: An Investment Approach*：q-factor 模型来源；官方数据文档记录组合形成和会计字段口径。 [论文/研究页](https://global-q.org/) · [技术数据说明](https://global-q.org/uploads/1/2/2/6/122679606/factorstd_2020june.pdf)
- Chen and Zimmermann, *Open Source Cross-Sectional Asset Pricing*：学术信号与测试资产复现库；项目数据页记录 2026-10 发布迁移到 CRSP CIZ 与 Hugging Face，信号定义也持续修订，需锁定 release tag。 [项目与更新页](https://www.openassetpricing.com/) · [官方代码说明](https://www.openassetpricing.com/code/)
- Chen and Zimmermann (2022), *Open Source Cross-Sectional Asset Pricing*：论文报告 319 项公司特征及相应复现设计。 [论文 PDF](https://cfr.ivo-welch.info/published/papers/chen2021open.pdf) · [Federal Reserve 论文与材料页](https://www.federalreserve.gov/econres/feds/open-source-cross-sectional-asset-pricing.htm)
- Stambaugh and Yuan (2017), *Mispricing Factors*：由市场、规模和两类聚合 mispricing 组合构成的四因子模型。 [论文页面](https://papers.ssrn.com/abstract=2626701)
- AQR Data Sets：QMJ、BAB、HML Devil、Value and Momentum Everywhere、动量等研究组合；数据页按月/日更新，索引日期需要在 connector 元数据中锁定，各数据集分别核验其方法和使用条款。 [官方数据目录](https://www.aqr.com/insights/datasets)
- MSCI Barra Equity Factor Models：商业风险/因子暴露模型。可接入用户获准取得的暴露、收益和风险矩阵；不得把商业模型数据或专有定义打包进 Finkit。 [模型目录](https://www.msci.com/data-and-analytics/factor-investing/equity-factor-models) · [MSCI 许可说明](https://ir.msci.com/node/19191)
- 本地现状：本计划“最新代码盘点”中的路径与测试均指向基线提交 `0eb584d1`。
