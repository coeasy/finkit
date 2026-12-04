# Alpha 因子库完整实现计划

> 经典因子家族的扩展清单（含 OpenAP、AQR、Fama–French 与组合模型的边界）见 [经典因子库接入范围与实施路线](CLASSIC_FACTOR_LIBRARIES_2026-11.md)。

> 盘点基线：`main` 分支，v0.3.2 文档更新提交 `b61f0f8`（2026-11-26）。
> 范围：Qlib Alpha158、Qlib Alpha360、GTJA Alpha191；WorldQuant 101 只记录来源和授权状态，不公开公式内容。
> 下文原计划记录目标范围；第 0 节持续记录实际实施、验证和授权状态。本工作区最新状态优先于后面的历史记录。

> **严格门禁时间边界：**上方 147/603 项公开 API 慢、24/160 项公式/核心慢，是 CDLTRISTAR 与 CDLHARAMICROSS 两项本轮优化之前的最后完整 Linux 门禁。两项优化分别有定向配对数据，但组合后的 603 项与 160 项严格门禁仍待重跑；这两项局部结果不代表发布门通过。

> **最新验收状态（2026-12-04，提交 `1498220`）：**Linux 安装 wheel 20 轮门有 193/603 个公开重叠案例和 63/160 个核心/代表公式案例中位数慢于 TA-Lib；几何平均分别为 1.398236× 与 1.1902×，0 API 错误、0 parity 失败。该门严格按案例判定，v0.7.0 尚未发布。具体清单见[最新 Linux 门禁报告](reports/talib-pr-head-1498220-linux-gate-20-2026-12-04/README.md)。

> **2026-12-03 最新候选更新：**CDLHARAMI 融合有限值检查后，40 轮配对在 1K/10K/100K/1M 均 40/40 轮快于基线，延迟降低 21.54%/25.54%/23.77%/25.61%，0 API/parity 错误；四档候选中位数快于 TA-Lib。最新 wheel SHA-256 `3FC141B8C6CF308D189E273451BF3616EFDE5414F9AE6CB6D1BF41E90818758A`。该候选的完整严格门禁尚未跑，仍不发布。详见[CDLHARAMI 配对报告](reports/talib-cdl-harami-fused-finite-check-paired-40-2026-12-03.md)。

> **2026-12-03 组合候选门禁复核：**已对含 CDLTRISTAR 与 CDLHARAMICROSS 优化的 wheel 完成公式/核心 20 轮：160 项、3,200 观测，0 API/parity 失败，几何平均 1.315021×，仍有 25 个慢案例。公开 API 全量 603 项只完成 2/20 轮诊断，0 错误/差异；其余轮次留待剩余优化稳定后执行最终门禁。本轮不构成公开 API 严格门通过。见[组合候选门禁状态](reports/talib-post-cdl-tristar-haramicross-multiround-20-2026-12-03/README.md)。

> **2026-12-03 当前 Linux 严格门禁：**最新完整候选 wheel 覆盖 201 API × 3 个规模 × 20 轮，147/603 个中位案例慢，涉及 77 个 API（按规模 52/33/62）；0 API/parity 失败，几何平均 1.4571×。另完成独立公式/核心 20 轮 × 160 项（3,200 观测），0 错误/差异、几何平均 1.3013×，但仍有 24 个慢案例。两个严格门均未通过；跨平台发布检查也未完成，v0.7.0 不发布。门禁、FOSC 单项复测及逐轮核心数据见[FOSC 性能报告](reports/talib-fosc-divide-hoist-2026-12-03.md)。此前 ERI 单遍与 MASSI 循环拆分的单项收益仍记录在[ERI 报告](reports/talib-eri-single-scan-2026-12-03.md)和[MASSI 报告](reports/talib-massi-split-loop-2026-12-03.md)，但它们的 145 项全量门禁是较早快照。

> **2026-12-03 ATR 标量 FMA 试验（拒绝）：**将 AVX2 稳态真波幅计算改为标量 FMA 后，40 组双向顺序配对中，公式与指标 API 的 8 个案例全部慢于 AVX2 基线，中位退化 12.6%–22.4%，0 API/parity 失败；源码已恢复 AVX2 分发。逐轮数据见[ATR 拒绝报告](reports/talib-atr-scalar-fma-rejected-2026-12-03.md)。

> **2026-12-03 ATR AVX2 异常分支合并试验（拒绝）：**将异常判断从每 lane 改为每四个 lane 一次，40 组双向配对的 8 个路径/规模有 4 项中位退化、其余改善不超过 1.41%；百万行指标回退 1.88%，1K 仍慢于 TA-Lib。API/parity 错误为 0，候选已恢复原路径，只保留正零回归测试。详见[ATR 异常分支拒绝报告](reports/talib-atr-exception-branch-rejected-2026-12-03.md)。

> **2026-12-03 SAR 默认 AF 饱和分支试验（拒绝）：**40 组双向配对中，1K/10K 只快 1.43%/0.46%，100K/1M 慢 1.38%/1.21%；四档公开 API 仍慢于 TA-Lib，0 错误/差异。候选已撤回；配对结果见[SAR 拒绝报告](reports/talib-sar-afcap-rejected-2026-12-03.md)。

> **2026-12-03 CDLTRISTAR 稳态窗口优化（接纳）：**预置 10 根范围窗口，以两个标量替代每行的通用滚动平均计数分支和三槽模运算历史。40 组双向配对的 1K/10K/100K/1M 中位延迟比基线分别低 29.27%/31.02%/31.62%/30.66%，四档中位数均快于 TA-Lib；160 个观察无 API/parity 失败。Release 定向测试通过。见[CDLTRISTAR 配对报告](reports/talib-cdl-tristar-steady-window-paired-40-2026-12-03.md)。

> **2026-12-03 CDLHARAMICROSS 固定窗口优化（接纳，严格门仍未过）：**预热 10 项真波幅并以固定环形缓存替换通用滚动平均热循环。40 组双向配对在 1K/10K/100K/1M 比同源基线快 15.27%/15.59%/15.72%/13.92%，各档 39/40 轮更快，0 API/parity 错误；候选相对 TA-Lib 为 0.952×/0.971×/0.992×/0.926×，仍未超过 TA-Lib。见[配对优化报告](reports/talib-cdl-haramicross-rolling-window-paired-40-2026-12-03.md)和逐轮数据。

> **2026-12-03 CDLIDENTICAL3CROWS 固定窗口优化（接纳）：**用 10 项真波幅预热与固定环形缓存替换通用滚动平均热路径，保持原更新顺序与信号规则。40 组双向配对在 1K/10K/100K/1M 比基线快 34.93%/39.43%/39.11%/36.58%；各档 37–40/40 轮更快于基线，并且四档候选中位数都快于 TA-Lib；160 次观察为 0 API/parity 错误。完整 603 案例严格门仍需在最终 wheel 重跑。详见[配对优化报告](reports/talib-cdl-identical3crows-rolling-window-paired-40-2026-12-03.md)。

> **2026-12-03 CDLTAKURI 稳态窗口优化（接纳）：**用前 10 根真波幅预热和固定环形窗口替代通用滚动平均稳态路径，保留短序列部分窗口行为。40 组双向配对在 1K/10K/100K/1M 比基线快 5.20%/3.27%/3.49%/2.58%，各档 30–37/40 轮更快，四档中位数均快于 TA-Lib；0 API/parity 错误。详见[配对优化报告](reports/talib-cdl-takuri-steady-window-paired-40-2026-12-03.md)。

> **2026-12-03 CDLHARAMI 融合有限值检查（接纳）：**删除独立全数组 candle-body 扫描，将有限值检测并入快路径，并复用首 11 根预热值；发现非有限数时回到原参考计算。40 轮双向配对 1K/10K/100K/1M 比基线快 21.54%/25.54%/23.77%/25.61%，160 次观察无错误或 parity 差异。详见[配对优化报告](reports/talib-cdl-harami-fused-finite-check-paired-40-2026-12-03.md)。

> **2026-12-03 CDLRISEFALL3METHODS 标量历史试验（拒绝）：**把五槽历史平均索引改成标量延迟槽后，40 轮配对在 1K/10K/100K/1M 仅快 0.86%/-0.04%/0.73%/1.05%，胜率 20–26/40；四档仍慢于 TA-Lib，数值 parity 通过但无可靠性能收益，改动已撤回。详见[试验报告](reports/talib-cdl-risefall3methods-history-scalar-rejected-2026-12-03.md)。

> **2026-12-03 CDL3OUTSIDE 输出写入试验（拒绝）：**省去热循环中逐行写零后，40 轮配对的 1K 快 5.18%，10K/100K 分别慢 1.99%/1.82%，1M 慢 14.21%且仅 1/40 轮胜出；0 API/parity 失败但长序列退化明显，源代码已恢复。详见[试验报告](reports/talib-cdl3outside-output-write-elision-rejected-2026-12-03.md)。

> **2026-12-03 CDLHARAMICROSS 固定窗口优化（待复测）：**用预热 10 项真波幅和固定环形缓存替代通用滚动平均计数路径，保持先移出最旧值、再加入当前值的求和顺序。候选已实现，需通过 Release 数值测试、wheel TA-Lib parity 与双向配对基准后才能接纳；结果未出前不改变发布门状态。

> **2026-12-03 MACDFIX 长序列 AVX2 分组试验（拒绝）：**30 轮交替顺序对比，短输入保持原路径，1M 输入候选相对基线慢 3.8%，对 TA-Lib 的 speed ratio 基本无变化；数值 parity 通过，但没有稳定性能收益，代码已撤回。原始数据与逐档比较见[试验报告](reports/talib-macdfix-avx2-block-trial-rejected-2026-12-03.md)。

> **2026-12-03 TSI 稳态循环拆分试验（拒绝）：**预热和稳态分开后，30 轮配对候选在 1K/100K/1M 分别比基线慢 10.1%/11.4%/11.4%；7 项 TSI Rust 测试和 wheel 数值 parity 均通过，但性能稳定退化，代码已撤回。见[试验报告](reports/talib-tsi-steady-split-rejected-2026-12-03.md)。

> **2026-12-03 当前执行决定：**WorldQuant 101 再分发授权尚未确认；按维护者最新决定，候选源码、金标、内置目录和发行包均不公开该公式集。已移除当前候选中的公式源、参考公式数据和调用入口；通用用户公式 API 继续可用。声明不构成授权。GTJA Alpha191 保持实验目录并单独披露来源与权利状态。

> **2026-12-03 当前状态：**候选包含 Qlib Alpha158/Alpha360、GTJA Alpha191、classic momentum/fundamental/value/liquidity/risk、OpenAP、JKP、HXZ、Global-q、中国 CH3/CH4、DGTW、Goyal–Welch、AQR、French、固定收益与期权等目录或数据适配器；WorldQuant 101 公式集已从待发布候选中移除。CLI 提供 `factor-catalog` 和 `factor-panel --library <name> --all`。PR #46 已整理为单一净化提交 `4e797025`；截至本次更新，GitHub 尚未为该新 head 报告 CI 检查，Linux 严格性能门仍未通过验证，v0.7.0 尚未发布。性能门、剩余 CI 和发布审查通过前不得打 tag 或发布。先前 head 的测量只作历史诊断，不代表当前候选结论。

> **2026-12-02 同提交 Linux 发布门复核：**PR #46 的 `3fd86f9f` 在 Ubuntu 22.04 / Python 3.12 / TA-Lib 0.8.1 上，20 轮核心/公式门有 54/160 项慢于 TA-Lib（几何平均 1.2114×），公开 API 门有 211/603 项慢（几何平均 1.3517×）；两组 API 错误和数值 parity 失败均为 0。失败主要集中在滚动/递推指标、价格变换和蜡烛形态，不能用 Windows 本地 wheel 的零慢项结果替代 Linux 发布门。**v0.7.0 当前仍未发布；Linux 严格性能门未通过前不发布。**分项与优先级见[Linux 同提交失败分析](reports/talib-linux-ci-failure-2026-12-02.md)。
>
> **Windows 性能参考（非发布门）：**Windows wheel 的 20 轮测量中 603 项公开同名 API 和 160 项核心/公式中位数均快于 TA-Lib，0 API/parity 错误，几何平均分别为 2.0479× 和 2.0951×。该平台结果不能替代 Linux 严格发布门。此前 292 条 WQ101/GTJA191 公式的 NumPy 核对仅为历史开发快照；WorldQuant 公式集不在当前源码或发行范围。GTJA 复合公式没有 TA-Lib 同构整库基准，使用固定面板与库内基线。Windows 机器结果见[全量性能报告](reports/talib-v0.7.0-final-wheel-public-20-2026-12-02.md)、[核心/公式报告](reports/talib-v0.7.0-final-wheel-core-20-2026-12-02.md)和[核心机器摘要](reports/talib-v0.7.0-final-wheel-core-20-2026-12-02.json)。具体数据源的字段映射/版本验收与权利状态审查仍按各目录适配范围跟踪。

> **2026-12-01 Alpha360 上游核验：**已从固定 Qlib 提交运行 Alpha360DL 的 360 条配置表达式，并使用 Qlib 的解析器与表达式运算类计算；61×360 矩阵与夹具逐格相同，11,340 个有限值最大绝对误差为 0、预热 NaN 掩码相同。验证通过内存行情适配器执行，未启动 Qlib 磁盘数据提供器；可用 scripts/verify_alpha360_qlib_runtime.py --qlib-source <固定提交的 Qlib checkout> 重跑。

> **2026-12-01 TSF/KC 优化后的最新 TA-Lib 20 轮严格门禁：**公开重叠 API 覆盖 201 个入口 × 1K/100K/1M，共 603 个案例、12,060 个配对观测；0 API 错误、0 parity 失败，几何平均加速 1.4087×，仍有 178/603 个案例的中位数慢于 TA-Lib（按规模 83/37/58）。公式/核心组覆盖 160 个案例、3,200 个观测，0 API 错误、0 parity 失败，几何平均加速 1.2547×，仍有 45/160 个案例慢（按 1K/10K/100K/1M 为 21/8/9/7）。严格性能门禁未通过，不发布 v0.7.0。最慢案例包括 HA@1M 0.519×、SUPERTREND@1K/100K/1M 0.531×/0.616×/0.638×、ERI@1M 0.587×；完整逐项中位数见[全量门禁报告](reports/talib-post-tsf-kc-multiround-20-2026-12-01/all-current-public-overlap/summary.md)与[核心/公式门禁报告](reports/talib-post-tsf-kc-multiround-20-2026-12-01/release-formula-core/summary.md)，逐轮机器数据均在同名目录。

> **2026-12-01 MACD 输出预热优化（已接纳）：**AVX2 快路径只初始化 MACD/Signal/Histogram 的预热 NaN 段，并在主递推中累计信号种子，不再整段预填再覆盖，也不回读 MACD 预热值。20 轮配对在 1K/10K/100K/1M 相对基线分别快 4.5%/10.0%/4.5%/22.3%，0 API 错误、0 parity 失败；相对 TA-Lib 的速度仍仅 0.731×/0.935×/0.972×/0.900×，还未达标，继续优化。详见[MACD 配对报告](reports/talib-macd-warmup-seed-paired-20-2026-12-01.md)及逐轮数据。

> **2026-12-01 ADOSC 默认参数 FMA 优化（已接纳）：**在 FMA CPU 上为 ADOSC(3,10) 加专用硬件 FMA 内核，其他 CPU 保留原实现。20 轮 wheel 配对在 1K/10K/100K/1M 比基线快 8.9%/11.3%/13.8%/8.2%，0 API 错误、0 parity 失败；相对 TA-Lib 仍为 0.974×/0.969×/0.982×/0.889×。当前全量 20 轮门禁早于 MACD/ADOSC 这两项改动，最终候选需重建 wheel 并重跑。详见[ADOSC 配对报告](reports/talib-adosc-fma-paired-20-2026-12-01.md)及逐轮数据。

> **2026-12-01 ADOSC AVX2 资金流计算（已接纳）：**在已接纳的 FMA 路径上用 AVX2 每批并行计算四根 bar 的独立资金流乘数/成交量乘积，累计量和 EMA 仍顺序更新。20 轮配对四档各 19 轮快于 FMA 基线，配对中位耗时下降 23.5%/28.5%/29.8%/13.3%，0 API 错误、0 parity 失败；候选相对 TA-Lib 为 1.221×/1.283×/1.446×/0.982×，1M 仍慢约 1.8%。详见[AVX2 配对报告](reports/talib-adosc-avx2-paired-20-2026-12-01.md)及逐轮数据。
> **2026-12-01 ADOSC AVX2 全有效分支候选（已拒绝）：**20 轮配对汇总中位耗时从基线至候选分别为 1.486→1.503、10.456→10.548、104.710→105.463、1593.824→1609.884 μs；四档汇总中位都未改善，轮次胜出为 6/20、10/20、8/20、12/20，0 API/parity 失败，已撤回。1M 相对 TA-Lib 仍为 0.998×。详见[拒绝报告](reports/talib-adosc-avx2-active-branch-rejected-2026-12-01.md)和原始配对数据。

> **2026-12-01 MACD 单遍融合候选（已拒绝）：**把 signal EMA 并入 MACD 主扫描的 20 轮配对，在 1K/10K/100K 慢 3.8%/7.1%/4.6%，1M 快 9.7%；0 API/parity 错误，但三个常见规模倒退，已撤回。保留单独已接纳的预热段优化。详见[融合候选报告](reports/talib-macd-fused-single-pass-rejected-2026-12-01.md)及逐轮机器数据。

> **2026-12-01 MACD 短序列标量分流候选（已拒绝）：**4K 以下走标量融合内核并避免 fallback 重复校验后，20 轮配对在 1K/10K/100K/1M 仍慢 20.7%/9.1%/5.5%/2.6%，0 API/parity 错误，已恢复原 AVX2 分界和 fallback。详见[短序列候选报告](reports/talib-macd-short-scalar-rejected-2026-12-01.md)及逐轮数据。

> **2026-12-01 KAMA 效率比分支候选（已拒绝）：**移除 `volatility <= period_change` 的截断分支后，中位改善只有 0.2%–2.1%，更快轮数 10–13/20；虽 0 API 错误、0 parity 失败，收益不足以排除噪声，已撤回。KAMA 慢项仍待实质优化。详见[KAMA 候选报告](reports/talib-kama-efficiency-branch-rejected-2026-12-01.md)及逐轮机器数据。

> **2026-12-01 RVI unscaled weighted-sum 候选（已拒绝）：**用四值差分环递推两条未缩放四点加权和，并每 64 根 bar 重建。20 轮配对的候选中位数在 1K/10K/100K/1M 全部慢于基线，更快轮数仅 6–10/20；0 API/parity 错误但没有性能收益，已恢复 `wavg4` 直接计算。详见[RVI 候选报告](reports/talib-rvi-unscaled-wsum-rejected-2026-12-01.md)及逐轮数据。

> **2026-12-01 最新 TA-Lib 20 轮严格门禁：**接纳 DEMA 融合校验优化后的 wheel 覆盖 201 个公开重叠 API × 1K/100K/1M，共 603 案例、12,060 观测；0 API 错误、0 parity 失败，几何平均加速 1.4091×，仍有 181/603 项的 20 轮中位数慢于 TA-Lib（按规模 84/39/58）。公式/核心子集有 45/160 项慢、几何平均 1.2537×。严格门槛未通过，不发布 v0.7.0；见[DEMA 后全量报告](reports/talib-post-dema-fused-multiround-20-2026-12-01.md)及[逐轮机器数据](reports/talib-post-dema-fused-multiround-20-2026-12-01/)。

> **2026-12-01 DEMA 融合优化配对复测：**20 轮四种规模均改善 11.9%–21.9%，10K/100K/1M 中位速度高于 TA-Lib；1K 仍为 0.881×。0 API 错误、0 parity 失败，已接纳该改动。详细数据见[DEMA 配对复测](reports/talib-dema-fused-paired-20-2026-12-01.md)。

> **2026-12-01 DEMA FMA 候选（已拒绝）：**20 轮配对在 1K/10K/100K/1M 全部变慢 13%–20%，0/20 轮更快；数值 parity 通过但已撤回。详见[候选复测](reports/talib-dema-fma-candidate-paired-20-2026-12-01.md)。

> **2026-12-01 KAMA SIMD 校验候选（已拒绝）：**20 轮配对无稳定改善，1M 慢 1.3%；保留原标量扫描。详情见[KAMA 配对复测](reports/talib-kama-simd-validation-candidate-20-2026-12-01.md)。

> **2026-12-01 HA 直接写输出候选（已拒绝）：**将 AVX2 分块中每四行的 `HA_Open` 栈缓冲改为直接写入输出列后重读，20 轮配对在 1K/100K/1M 分别慢 29.4%/9.3%/7.2%，0 API/parity 错误；已撤回，保留原栈缓冲路径。详见[HA 输出列候选复测](reports/talib-ha-output-column-rejected-2026-12-01.md)及逐轮数据。

> **2026-12-01 TSF 反向权重优化（已接纳）：**改用 TA-Lib 同向的反向滚动权重，每 32 个窗口重建累加和以控制漂移。安装 wheel 20 轮配对在 1K/100K/1M 比上一候选分别快 33.3%/43.3%/37.1%，且比 TA-Lib 快 1.082×/1.464×/1.199×；各规模 20/20 轮更快，0 API 错误、0 parity 失败。无周期重建的试版未通过长序列 golden，已由周期重建修复；当前 TSF 定向 7/7、TA-Lib golden 28/28 通过。完整全库严格门禁仍需重跑。详见[TSF 优化报告](reports/talib-tsf-reverse-reseed-optimization-2026-12-01.md)及配对机器数据。

> **2026-12-01 KC 融合校验（已接纳）：**移除全数组 HIGH/LOW/CLOSE 预扫描，在融合 EMA/ATR 计算读取输入时检查有限值，异常时重走兼容计算。20 轮配对在 1K/100K/1M 比原版快 13.8%/9.5%/9.3%，0 API 错误、0 parity 失败；100K/1M 快于 TA-Lib，1K 仍慢。TA-Lib golden 28/28 通过。详见[KC 配对优化报告](reports/talib-kc-integrated-validation-scan-optimization-2026-12-01.md)。

> **2026-12-01 KC ATR FMA 候选（已拒绝）：**等价的乘加递推在 1K/100K/1M 分别慢 18.8%/12.5%/6.7%，虽 0 parity 失败但仅 1/20、1/20、5/20 轮更快；已撤回。详见[KC FMA 否决报告](reports/talib-kc-fma-rejected-2026-12-01.md)。

> **2026-12-01 KC 默认参数专用化（已拒绝）：**`KC(20,10,2.0)` const-generic 路径在 1K 基本持平、100K/1M 慢 1.7%/0.7%，没有稳定收益，已撤回。详见[专用化复测](reports/talib-kc-default-specialization-rejected-2026-12-01.md)。

> **2026-12-01 短序列价格变换阈值候选（已拒绝）：**20 轮测量显示 1K 上 AVGPRICE/MEDPRICE/TYPPRICE/WCLPRICE 慢 73%–91%，100K/1M 基本持平或不稳定；已恢复 4,096 长度分流。详情见[候选复测](reports/talib-price-transform-fast-path-threshold-20-2026-12-01.md)。

> **经典库“全部接入”的范围：**按 [经典因子库范围表](CLASSIC_FACTOR_LIBRARIES_2026-11.md) 锁定有稳定来源、版本、字段契约和验收样例的公开目录，提供统一发现 API 与匹配数据形态的调用入口；这包括特征/公式库、单证券学术信号、组合收益模型和本地数据适配器。学术异常因子文献没有封闭全集，数据适配也不等于从原始市场/财报重建论文组合。MSCI/Barra、Bloomberg、FactSet、WorldQuant BRAIN 等专有库只支持用户自有授权数据适配；不承诺穷尽所有已发表因子，也不打包未授权数据。

> **2026-12-01 价值因子增量：**新增 `classic_value`，以 Fama–French book-to-market 特征为锚点，另提供 earnings-to-price、cash-flow-to-price、sales-to-price 与 dividend-yield 五项点时单证券比率。输入由调用方按公开日对齐并保持币种/期间一致；这是特征目录，不是 HML 组合回报的独立重建。

> **2026-12-01 当前回归收口：**本轮新增价值目录后，Linux `cargo test --release --offline --locked -p qx-finkit` 全量通过：3,155 个单元测试、全部集成测试及 243 个 doctest 通过（1 个单元测试与 6 个 doctest 忽略）；安装候选 wheel 的 Python 套件 181 passed、5 skipped，97 个注册类型的动态 stub 检查通过。WQ101/GTJA191 目录生成器、Rust 格式和 wheel 内容检查均通过。Wheel 当前枚举 8 个因子库，其中 `classic_value` 5 项、GTJA 191 项、WQ 101 项；该 wheel 是未发布的 0.7.0 候选，不代表 TA-Lib 性能门禁通过。

> **历史授权状态（2026-11-30 至 2026-12-03）：**2026-11-30 曾因再分发权未确认而移除公式源文件、金标与入口；2026-12-01 暂时恢复实验目录；2026-12-03 按最新决定再次从发布候选中移除，直至取得明确授权。本文中记录当时测试结果的段落均为历史快照，不表示当前包包含公式。

> **严格发布门禁基线（2026-11-30，分支 `codex/factor-libraries-v0.7.0-sanitized`，候选 commit `39de929711e5551ae99ded8d986eeff3d4ff73a3`）：**公开 wheel 版本为 `0.7.0`，但尚未发布。TA-Lib 0.8.1 全部 201 个同名入口 × 1K/100K/1M 做 20 轮复测，共 12,060 个观测、0 API 错误、0 parity 失败；几何平均加速 1.3143×，仍有 207/603 个逐案例中位数慢于 TA-Lib。32 个核心指标 + 8 条代表公式 × 4 个长度的公式/核心门禁共 3,200 个观测、0 API 错误、0 parity 失败；几何平均加速 1.2191×，有 47/160 个案例慢。完整慢项、逐项中位耗时和优先级见[候选 20 轮安装版报告](reports/talib-candidate-39de9297-multiround-20.md)；这 8 条代表公式不等于 WQ101/GTJA191 全目录，也不能代表 Alpha158/360 因子矩阵有同构 TA-Lib 对照。该基线严格“全部快于 TA-Lib”门槛未通过，因此不打 tag、不发布。
>
> **代码回归验证（2026-11-30，清理 WQ 内容后的候选）：**`cargo test --release -p qx-finkit --locked` 全量通过，单元、集成与 doctest 均通过（243 个 doctest 通过、6 个忽略）；Python 绑定套件 173 passed、4 skipped；`cargo fmt --all -- --check`、GTJA 生成器检查及差异空白检查通过。Linux abi3 wheel 安装后，运行时仅枚举 `alpha158`、`amihud`、`gtja_alpha191`，GTJA 返回 185 项；发行 wheel 中 WQ101 公式扫描为 0。任何后续性能改动仍需重新构建 wheel 并跑回归。
>
> **最新候选定向回归（2026-11-30）：**RMA FMA 后运行 `cargo test --offline --locked -p qx-finkit --lib rma`，34 项筛选测试通过；随后 ATR FMA 后运行 `cargo test --offline --locked -p qx-finkit --lib atr_fma_path_matches_scalar_reference_with_nan_and_tail`，1 项测试通过；另对波动模块筛选运行 98 项测试全部通过。`cargo fmt --all -- --check` 与 `git diff --check` 通过。完整 Rust/Python 回归仍需对最终候选重跑。

> **数学变换聚焦优化（2026-11-30）：**ACOS/ASIN/ATAN/COS/COSH/EXP/LN/LOG10/SIN/SINH/TAN/TANH 使用 Linux x86_64 glibc 的 AVX `libmvec` 内核，小数组单流计算，大数组按 16,384 行分块并行。已安装 wheel 对 12 个函数 × 1K/100K/1M 做 20 轮，共 720 个观测、0 API 错误、0 parity 失败、0 慢案例，几何平均快 3.7490×；详细逐案例中位数和目标平台边界见[数学变换性能报告](reports/talib-math-transform-libmvec-2026-11-30.md)。

> **AC 前当前工作区候选 20 轮门禁（2026-12-01，未提交）：**Linux x86_64 安装版候选包含 12 个 glibc 数学变换向量实现、RMA/ATR FMA 和 MACD 输出直写；基线提交 `39de9297`，wheel 从当前脏工作区构建。公式/核心组 160 个案例共 3,200 观测，有 47 项中位数慢于 TA-Lib，几何平均 1.2367×；全部 201 个公开重叠 API × 1K/100K/1M 共 12,060 观测，有 194/603 项慢（按长度 87/45/62），几何平均 1.3814×。两组均 0 API 错误、0 parity 失败，但逐项性能门槛未通过，不能发布。完整慢项与逐案例数据见[当前候选 20 轮报告](reports/talib-current-candidate-multiround-20-2026-12-01.md)。
> **2026-12-01 WQ101 发行指示（已被 2026-12-03 决定取代）：**当时曾要求随新版发行并附权利状态说明；最新决定是在授权未确认时不公开公式内容，因此当前候选已移除相关实现。

> **2026-12-01 既有全量回归：**新增经典流动性目录后，Linux release Rust 全量测试通过（3,155 个单元测试通过、1 个忽略；集成测试和 243 个 doctest 通过、6 个忽略）；安装版 Python 套件为 176 passed、5 skipped。该回归早于 AC 专用优化和本轮 `classic_fundamental`/`factor_catalog()` 增量，不能代表当前工作区；当前完整回归仍待重跑。

> **统一发现 API 与基本面信号增量（2026-12-01）：**Python `factor_catalog()` 汇总当前运行时注册的特征集、因子库、组合模型和数据源适配器，带 namespaced ID、可调用状态、字段依赖、来源和数据条款提示，不包含公式文本或数据行。`classic_fundamental` 现含 accruals、gross profitability、asset growth、one-year share issuance 以及 Piotroski 九信号 `F_SCORE`。ROA、CFO-to-assets 等当前/前期比率须由调用方使用一致资产基数预先计算，并按公开可用日与同口径上一财期对齐；13 个输入任何一个为 NaN 或无穷值时，F-score 返回 NaN。不声称重建论文组合。来源锚定 Sloan (1996)、Novy–Marx (2013)、Cooper–Gulen–Schill (2008)、Pontiff–Woodgate (2008)、Piotroski (2000)。验证：Windows release Rust F-score 数值测试 1/1 通过（含 9/3 分及 NaN/Inf 传播）；使用当前源码重建的本机扩展运行 Python 因子库套件 29/29 通过；`cargo fmt --all -- --check` 与 `git diff --check` 通过。此项未改变 TA-Lib 同名指标；v0.7.0 的全量严格性能门禁仍未通过。

> **AC 专用内核后续诊断（2026-12-01）：**默认 AC(5,34,5) 用中间价环缓存和常量专用内核，配对 20 轮在 1K/100K/1M 均快于 TA-Lib且 parity 通过；Rust 聚焦单元测试通过。随后对 AC wheel 做了一轮完整 603 案例诊断，慢项由 AC 前完整 20 轮的 194 降至单轮 191（按 1K/100K/1M 为 84/44/63），0 API/parity 错误。该结果只用于分诊，非 20 轮严格中位门禁。最慢项为 SUPERTREND@1K、RMA@1K、SMI@1M；完整逐项数据见[AC 后单轮报告](reports/talib-after-ac-diagnostic-2026-12-01.md)。正式发布门禁需在后续优化收敛后重跑。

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

## 0. 当前执行状态（截至 2026-11-30）

- **Alpha158**：现有 158 个公式库保持不变；新增 Rust `FeatureMatrix` 有序矩阵入口、Python `feature_set("alpha158")` 和 CLI `features alpha158`，沿用 Qlib 表达式顺序。
- **Alpha360**：新增 360 列实现与相同三种调用面；按 Qlib 字段组顺序、滞后、归一化及 NaN 预热定义实现。固定 Qlib 提交的 360 条表达式经 Qlib 解析器和表达式运算类在内存行情提供器上运行，与 61×360 参考矩阵逐格完全相同（11,340 个有限值最大绝对误差 0，NaN 预热掩码一致）；该核验不启动 Qlib 磁盘数据提供器。复现脚本为 `scripts/verify_alpha360_qlib_runtime.py`。Rust 单元测试、Python 绑定编译、隔离环境 Python 调用测试和 CLI 集成测试通过；详见[Qlib 运行时核验记录](reports/alpha360-qlib-runtime-verification-2026-12-01.md)。
- **WorldQuant 101**：因再分发权未确认，公式源、金标、内置目录和发行包均已从当前候选中排除；保留不含公式的状态说明。取得明确授权后再重新评估。
- **GTJA Alpha191（本工作区）**：`factor_library("gtja_alpha191")` 提供 191 项编号目录和 Rust/Python 面板 API。补充 `RET`、成交额/VWAP、基准字段及 `HD/LD/TR/DTM/DBM/SEQUENCE` 派生输入，以及 TSRANK、rolling regression、SUMIF、FILTER 等面板算子。单预测变量 `REGBETA` 使用滚动充分统计量，将每股每窗重复回归降为 O(1) 更新。Alpha28/30/36/143/165/166/183 的扫描歧义在清单中标注了修订口径。官方 DolphinDB 文档已核对横截面 `RANK/TSRANK` 百分位、`SMA` 平滑参数及 `SUMAC` 解释；其公开 `191_data.zip` 仅含原始 `datatest.csv`（无逐因子期望输出），因此不能直接充当数值金标。权利状态未确认，见 [GTJA Alpha191 声明](NOTICE-GTJA-ALPHA191.md)。
- **经典资产定价模型（本工作区）**：新增独立 Rust/Python `factor_model(...)` 接口，提供 Fama–French 3/5/6、Carhart 4、Hou–Xue–Zhang q/q⁵、Liu–Stambaugh–Yuan 中国 CH3/CH4、Pástor–Stambaugh 4（非交易与交易型）、Stambaugh–Yuan 4、Fung–Hsieh 7 的规范因子列顺序和 OLS 暴露拟合；`fit_factor_exposures(...)` 支持调用者自定义/授权因子列。CH3/CH4 仅接受调用者已对齐的 `mkt/smb/vmg[/pmo]` 收益输入，A 股组合形成和专用数据文件适配仍待实现。OpenAP 可选上游连接器、French/AQR 本地文件读取器已接入；官方数据自动获取、组合再构造与各源数据使用条款仍待实现/审核。
- **版本与发布**：`v0.3.2` 已从提交 `3c11bac7` 发布；`v0.4.0` 已从提交 `dde6b19d` 发布；`v0.5.0` 已从提交 `4a5dd6397cdb1b98229efdfb29e5f5d5840493c4` 发布；`v0.6.0` 已从提交 `58e1d7692a8e19c616f7f5b500622ed47f5552bf` 发布。v0.5.0 的同提交 7 项发布门禁与 5 个 tag 工作流均通过；GitHub Release 有 28 个资产，三个校验清单的 25 个条目均与资产 SHA-256 匹配；`qx-finkit 0.5.0` 已在 crates.io 和 PyPI 上架，PyPI 提供四个平台 wheel。v0.6.0 的具体变更见下方发布记录。
- **v0.4.0 交付**：新增 `FactorPanel` 行优先 `time × symbols` 输入/输出；同一表达式内滚动算子沿证券列计算，横截面 rank / scale / neutralize 沿日期计算，并补 `RETURNS`、`ADV{d}` 派生。Rust、Python 二维数组、CLI `factor-panel` 和版本化 `factor.panel.v1` JSON 入口已发布，不含新增 WQ 公式文本。
- **v0.5.0 交付**：新增运行时用户表达式库入口及 CLI JSON manifest 入口，表达式由调用者提供、不写入 Finkit 内置 WQ 目录或发行包。Rust、Python 和 CLI 的实现已通过本地构建检查及同提交发布 CI，并已随 v0.5.0 发布。
- **WQ 来源和权利状态**：论文称 WorldQuant 保留相关权利；当前未确认单独再分发授权。按维护者最新决定，候选不包含公式内容、参考公式数据、运行时目录或发行包；只有取得明确授权后才重新评估。详见[权利状态说明](NOTICE-WQ101.md)。
- **其他经典库候选**：GTJA Alpha191 已接入本地实验库并建立面板运行/性能基线，逐式数值审计仍待完成。Fama–French 3/5/6、Carhart 4、Hou–Xue–Zhang q4/q5、Stambaugh–Yuan 4、Fung–Hsieh 7 的规范列和 OLS 暴露拟合已接入；官方数据获取与组合重建仍需 source-specific 数据和口径。OpenAP 上游连接器与 French/AQR 本地数据读取器也已接入，后续固定发布版本和 schema，不把这些组合收益模型塞入单证券 `FactorLibrary`。更多家族与接入边界见[经典因子库路线](CLASSIC_FACTOR_LIBRARIES_2026-11.md)。
- **Amihud 与 Pástor–Stambaugh 流动性（本轮扩展）**：内置 `factor_library("amihud")` 提供面板版 `ILLIQ_21D` 与 `ILLIQ_252D`，采用 `mean(abs(return) / dollar_volume)`，returns 口径为简单小数收益。无效收益和非正成交额不进入均值，窗口要求完整交易日跨度；成交额可由 `amount`/`dollar_volume` 输入或 `vwap/close × volume` 派生。252 日滚动值不等同于论文年度样本均值。Rust release Criterion 固定 1,000×50 两因子 sweep 为 853.72 µs 中位数、117.13M 输出单元/秒；这不是与 TA-Lib 比较。新增 `load_pastor_stambaugh_dataset()` 解析作者的月度文本数据，并在暴露模型目录提供非交易 `ps4` 和交易型 `ps4_traded` 两个口径。数据来源及字段语义见[Chicago Booth 作者数据页](https://faculty.chicagobooth.edu/lubos-pastor/data)；读取器不下载或打包数据。
- **本轮回归结果**：`cargo test -p qx-finkit` 全部通过（包括文档测试 243 通过、6 忽略）；Python 绑定测试在 TA-Lib 0.8.1 环境下 180 项通过。默认 Python 环境 TA-Lib 版本缺少 5 个参考 API，因此完整绑定套件改在锁定环境执行；没有将环境缺失误报为实现失败。
- **2026-12-01 经典库接入**：新增 `load_pastor_stambaugh_dataset()` 读取作者月度文件、校验月份顺序并把交易型 LIQ_V 的 `-99` 缺失标记映射为 NaN；因子模型目录新增非交易与交易型 PS4 暴露口径。新增 Python 数据解析用例通过；Rust 因子模型目录 4 项测试通过；使用最新源码构建的 Linux abi3 wheel 中，因子模型 Python 用例 8 项通过。该读取器不下载或打包上游数据，流动性创新的独立市场聚合重建尚未实现。
- **2026-12-01 经典个股信号**：新增 `classic_momentum` 面板目录，提供按 21/252 个交易日约定计算的 3/6/9/12-1 动量、前月反转和 52 周高点特征，全部按编译后的面板公式执行。定义分别锚定 Jegadeesh (1990)、Jegadeesh–Titman (1993) 与 George–Hwang (2004)；该目录明确为日频代理信号，不代替论文的月频采样、排序组合构建或收益复现。参考：[Jegadeesh 1990](https://doi.org/10.1111/j.1540-6261.1990.tb05110.x)、[Jegadeesh–Titman 1993](https://doi.org/10.1111/j.1540-6261.1993.tb04702.x)、[George–Hwang 2004](https://doi.org/10.1111/j.1540-6261.2004.00695.x)。
- **2026-12-01 经典流动性目录**：新增 `classic_liquidity` 统一入口，含 Amihud ILLIQ 21/252 日均值、Roll 价差估计和 Corwin–Schultz 高低价估计的 21/252 日版本。Roll 有限输入路径改为可移除在线协方差，复杂度从每个窗口重扫降为 O(n)；非有限输入继续走通用参考路径。窗口、单位和预热规则见[经典库范围文档](CLASSIC_FACTOR_LIBRARIES_2026-11.md)；对应论文：[Roll (1984)](https://doi.org/10.1111/j.1540-6261.1984.tb03897.x)、[Corwin–Schultz (2012)](https://doi.org/10.1111/j.1540-6261.2012.01729.x)。这两类估计没有直接同语义 TA-Lib API，不混入 603 个 TA-Lib 重叠案例门禁。
- **2026-12-01 性能候选处置**：TRIX FMA 经过 20 轮交替配对测量，三个长度的中位耗时均比原实现增加 14.4%–20.8%，候选已拒绝且源码已恢复；0 API 错误、0 parity 失败。见[TRIX FMA 拒绝报告](reports/talib-trix-fma-rejected-2026-11-30.md)。
- **2026-12-01 RMA 输出路径实验**：将 `RMA` 改为直接写入 NumPy 返回数组，20 轮交替配对后，1K/100K/1M 的配对延迟分别慢 0.58%、快 0.37%、慢 1.16%；未在三个规模上稳定获益，源码已恢复，0 API 错误、0 parity 失败。见[RMA 直写拒绝报告](reports/talib-rma-direct-output-rejected-2026-12-01.md)。
- **2026-12-01 ERI 有限值扫描实验**：将 SIMD 预扫描改为递推循环中的逐样本检查，20 轮配对后 1K/100K/1M 分别慢 8.37%、慢 3.56%、快 0.52%；小、中输入回退且大输入收益不足，候选已撤回，0 API 错误、0 parity 失败。见[ERI 内联检查拒绝报告](reports/talib-eri-inline-validation-rejected-2026-12-01.md)。
- **2026-12-01 RMA AVX2 前缀扫描实验**：尝试每批并行计算四个递推值并对异常数据回退标量；专项标量参考测试通过，20 轮配对后 1K/100K/1M 分别慢 0.98%、1.93%、1.76%，已撤回，0 API 错误、0 parity 失败。见[RMA AVX2 拒绝报告](reports/talib-rma-avx2-prefix-rejected-2026-12-01.md)。
- **此前完整性能门禁（DEMA 候选，2026-12-01）**：20 轮复测有 45/160 个公式/核心中位案例慢、181/603 个全量重叠案例慢（按 1K/100K/1M 为 84/39/58），0 API 错误、0 parity 失败；几何平均分别为 1.2537× 与 1.4091×。严格逐项性能门槛仍未通过，不创建 v0.7.0 tag 或发行包。详见[最新 20 轮性能报告](reports/talib-post-dema-fused-multiround-20-2026-12-01.md)。
- **性能现状（最新安装 wheel）**：候选 `39de9297` 的最新 20 轮全量对照显示，TA-Lib 同名 API 的 603 个中位案例有 194 个慢（按 1K/100K/1M 分别为 87/45/62，几何平均加速 1.3814×）；公式/核心组 160 个中位案例有 47 个慢。两组均 0 API 错误、0 parity 失败，但严格逐项性能门槛未通过，故尚不发布。完整结果见[当前候选 20 轮报告](reports/talib-current-candidate-multiround-20-2026-12-01.md)。Alpha158/360 没有同构的 TA-Lib 整库基准；GTJA 复合公式也不能拿单个 TA-Lib 指标冒充等价比较。必须分开验收：同语义算子逐项对比 TA-Lib，复合因子比较参考值、执行时间、吞吐和内存。平均 speedup 不作为逐项达标的替代。
- **历史验证记录**：v0.4.0 发布前面板 Rust、CLI、FFI JSON、Python 与所选 Rust 工作区检查通过（242 项通过、6 项忽略）。v0.5.0 的格式和核心/CLI/Python 绑定构建检查通过；CI、文档、wheel、TA-Lib wheel 门禁、多语言发布、多平台构建和竞争基准均在发布提交上通过，release checklist 记录了仓库及校验和核验结果。
- **剩余门槛**：完成 GTJA191 逐项独立数值金标和语义审计；Alpha360 的 61×360 固定表达式夹具已逐格通过；固定 Qlib 提交的表达式运行时核验也通过，见本节 Qlib 运行时记录。WorldQuant 101 公式集因授权未确认而不纳入当前发布。TA-Lib 严格性能门禁和最终回归通过前不打 tag、不发布。
- **本工作区验收边界**：Alpha158/360、GTJA191、经典信号、组合模型与数据适配按各自来源、输入契约和权利状态逐项验收。WorldQuant 101 公式集不进入源码和发行物，只有获得明确授权后才重新评估。
> **历史代码核对快照：**已刷新且无新增提交的 `origin/main` 与本地 `main` 同步，保留此前用户要求的 TA-Lib 优化改动。WQ API 可查询 101 项目录，GTJA API 可查询 191 项目录；生成器检查均通过，Rust/Python 调用及 CLI 面板入口已接入。该轮 binary SIMD 候选有 96 个观测未达逐项速度目标；完整 JSON 和逐规模慢项表见[历史性能记录](factor-formula-performance.md)及[慢项明细](reports/talib-all-current-gate-2026-11-28-binary-simd-candidate-summary.md)。WQ101/GTJA191 的逐项独立数值金标尚未完成。

### 经典因子库候选及实施优先级

| 候选 | 类型 / 价值 | 参考源 | 实施建议 / 门槛 |
|---|---|---|---|
| Qlib Alpha158 / Alpha360 | 单股价量特征矩阵，已有实现 | Microsoft Qlib loader/handler | 不重复造定义；优先做跨列共享计算、内存/延迟门禁和语义兼容。 |
| WorldQuant 101 | 公式型短周期 alpha，跨证券排名和分组中性 | Kakushadze 论文 Appendix A/B | 暂缓实现与发布：再分发授权未确认，当前不包含公式文本、金标、内置目录或发行文件；获明确授权后重新评估。 |
| GTJA Alpha191 | A 股短周期价量公式，191/191 项实验目录 | 国泰君安《基于短周期价量特征的多因子选股体系》；DolphinDB 用于字段/口径交叉核对 | `gtja_alpha191` 全部采用面板入口；恢复完整目录后的全项执行、数值金标与规模/内存基准待重跑。逐条参考数值核验、复权/VWAP/成交额/基准口径及同语义算子对照仍待完成。再分发授权未确认；详见声明。 |
| Fama–French 3/5、Carhart 4 | 组合收益因子模型，用于资产定价解释和风险暴露估计 | Ken French Data Library；Carhart (1997) | 独立的组合构造/时间序列回归模块，不归入单股 `FactorLibrary`。需要市场、无风险收益、规模、账面权益、盈利、投资、动量与组合形成规则。 |
| Hou–Xue–Zhang q / q⁵ | 市场、规模、投资、盈利及扩展预期增长组合因子 | Global-q technical documentation / paper | 独立模型模块；需要基本面点时数据与严格形成日/滞后规则，不可用技术指标近似。先复现官方因子数据，再做因子构建。 |
| Open Source Asset Pricing signals | 数百个学术横截面异常信号与复现数据 | Open Source Asset Pricing | 第三优先研究连接器。逐信号登记论文、字段、形成方法、样本、数据使用条款；先固定独立参考数据，再筛选适合 Rust 的 signal 实现。 |

因子类库包括特征矩阵、单股/横截面信号及组合收益模型。当前工作区提供 Alpha158/360、GTJA191（191 项实验目录）、经典信号、Amihud、Pástor–Stambaugh 数据读取器与组合模型接口。WorldQuant 101 公式集因权利未确认而不在当前源码或发行范围内；GTJA 权利状态见独立声明。

### 还能接入的经典库及“全部”的边界

“全部因子”没有稳定的有限清单：新论文会持续增加信号，研究因子的定义还可能随数据源、样本筛选、财务报告可见日、复权和组合形成规则变化。项目可以承诺实现一个版本化、来源明确的有限目录；不能声称穷尽全部学术因子，也不能把不完整输入下的公式结果描述为论文复现。

可接入的经典家族包括 Qlib Alpha158/360、GTJA Alpha191、OpenAP 与 JKP 学术信号、Hou–Xue–Zhang 452 项异常目录、Fama–French/Carhart/q/q⁵/Stambaugh–Yuan 模型、AQR 组合数据，以及中国市场 CH-3/CH-4。不同对象的输出和输入契约不同，必须分别验证；全球文献集合没有可承诺穷尽的固定边界。WorldQuant 101 只有在再分发授权确认后才重新纳入评估。

| 因子集 | 典型内容 | 可对接形式 | 主要前置条件 |
|---|---|---|---|
| Qlib Alpha158 / Alpha360、GTJA Alpha191 | 价量特征和短周期面板公式 | `feature_set(...)` / `factor_library(...).evaluate_panel(...)` | 按各自版本和输入契约逐项验收；WorldQuant 101 公式集因权利未确认而不公开。 |
| Open Source Cross-Sectional Asset Pricing（OpenAP） | 论文最初报告 319 项特征；2026.10 官方数据版本列出 212 predictors、114 placebos，数据至 2025-12，采用 CRSP CIZ | 已接入 `openap_source()`：通过可选的上游 OpenAP Python 客户端按 release/revision 获取信号目录、公司特征和组合收益；不复制上游代码或数据 | 官方数据集标注 CC BY 4.0；上游下载客户端 GPL-2.0。两者许可分开披露，Finkit 不打包依赖或数据。公式从 WRDS 重建、全历史再构造与本地缓存索引仍未实现。 |
| Jensen–Kelly–Pedersen Global Factor Data（JKP） | 153 个特征、13 个主题、93 个国家及持续扩展的数据目录 | Python `load_jkp_dataset()` 已读取调用者下载的因子收益、组合收益、行业及 WRDS 派生表，并附带数据类型、来源、revision/as-of 与许可元数据；不下载或打包数据 | 公开预计算组合数据为 CC BY-NC 4.0；stock-level/firm-characteristic 派生数据需符合用户的 WRDS/vendor 条款。在线目录发现、固定上游 schema 清单和本地组合重算仍未实现。 |
| Fama–French 3/5、Carhart 4、行业/风格组合 | 市场、规模、价值、盈利、投资、动量等组合收益序列及参考组合 | 独立 `factor_model` / 数据集接口，提供官方序列加载、组合收益构造和滚动暴露回归 | Ken French 数据库提供因子、组合排序和历史版本；自行构造仍需证券收益、风险无风险利率、会计字段、断点和形成规则。 |
| Hou–Xue–Zhang q / q⁵ | 市场、规模、投资、盈利，以及 q⁵ 的预期增长因子和基准组合 | 独立资产定价模型/组合构造模块，不并入 `FactorLibrary` 单股公式语义 | 需严格复现 CRSP/Compustat 样本筛选、会计时点和季度/年度形成规则；官方数据与技术说明可作版本化金标。 |
| Hou–Xue–Zhang Replicating Anomalies | 论文数据目录涵盖 452 个异常变量；Global-q 已发布 q/q⁵ 及部分异常相关材料 | 锁定论文/数据版本的 anomaly catalog 和官方文件读取；与 OpenAP/JKP 按论文、信号 ID 和口径交叉映射，避免把重叠信号重复注册 | 452 是论文研究目录规模，不表示可由单一 OHLCV 公式全部计算。完全重建通常需要点时 CRSP/Compustat 等原始数据、论文筛选及组合形成规则；数据和代码许可分开核验。 |
| Stambaugh–Yuan Mispricing | 市场、规模和由 11 类异常特征聚合而成的 mispricing 组合因子 | `factor_model` 中的已发布因子数据适配 + 可选的组合再构造 | 再构造需要论文指定的异常信号、排序聚类、断点及点时基本面/收益数据；不能只用因子名称代替实现。 |
| AQR 学术因子数据 | QMJ、BAB、HML Devil、Value and Momentum Everywhere、Time-Series Momentum 等研究组合 | 版本化数据集连接器与因子暴露回归；逐个数据集尊重其下载和使用条款 | 不同数据集的市场、频率和更新日期不同；先保存原始文件版本、下载日期、来源和数据页条款。 |
| Fung–Hsieh 7 因子 | 对冲基金收益基准：股票市场/规模、利率/信用利差，以及债券、外汇、商品趋势策略因子 | 独立 `factor_model` 和可选上游数据连接器；不作为证券横截面 alpha | 需固定上游系列、发布日期、回报单位与月度时间戳；模型系数可随时间变化，静态 OLS 只提供基线。 |
| DGTW 特征匹配基准 | 市值、账面市值比、过去收益三重排序形成的 125 个基准组合及选股/择时归因 | 组合收益数据集和持仓绩效归因接口 | 需要点时持仓和证券特征、年度断点/组合形成规则及再平衡收益；没有这些输入时只读取用户提供的基准收益。 |
| Pástor–Stambaugh / Amihud 流动性 | 市场流动性风险因子、个股价格冲击/非流动性信号 | Amihud `factor_library("amihud")`、`load_pastor_stambaugh_dataset()` 和 `ps4` / `ps4_traded` 暴露模型已接入 | 公开月度因子文件可本地读取；从日收益/成交量独立重建非交易创新仍需市场聚合输入。Amihud 需要收益与美元成交额。字段频率和停牌/零成交处理必须写入版本定义。 |
| 中国 CH-3 / CH-4 | Liu–Stambaugh–Yuan 中国市场模型；CH-4 在 CH-3 上增加异常换手率/流动性因子 | 已接入 `factor_model("ch3")` / `factor_model("ch4")`，规范列为 `mkt/smb/vmg` 与 `mkt/smb/vmg/pmo`，并由通用 OLS 暴露 API 拟合 | 目前不解析专用源文件，也不重建因子组合。完整复现需固定 A 股样本筛选、退市收益、规模/价值排序和换手率过去月/过去年定义。 |
| Barra / MSCI 等商业风险模型 | 行业、国家、风格因子暴露与协方差/特异风险模型 | 支持读取用户合法取得的暴露、收益和风险矩阵；由用户数据驱动分析 | 模型定义和数据受商业许可控制。未取得授权时只提供通用矩阵/回归接口，不复制专有暴露、参数或模型数据。 |

因此建议把统一体验分成三个对象，而不是强行归并为一类：`feature_set` 产生单证券特征矩阵；`factor_library` 计算价量与横截面因子面板；`factor_model` 加载或构造组合因子收益并估计资产暴露。所有目录共用注册、查询、版本和来源元数据，但明确区分因子输出、投资组合收益和风险暴露。

`factor_model` 的规范目录与拟合 API 已落地，并新增 `fit_factor_exposures()` 作为调用者自定义/商业授权因子名的通用 OLS 入口；当前目录包括 Fama–French、Carhart、q/q⁵、Pástor–Stambaugh 非交易及交易型流动性口径、Stambaugh–Yuan、Fung–Hsieh 7。`load_pastor_stambaugh_dataset()` 解析作者的月度数据文件，不自动下载；暴露拟合仍要求调用者按月份对齐超额收益、市场/规模/价值因子和相应流动性序列。该接口不重现 Barra 等商业模型或做完整风险分解。OpenAP 有可选上游客户端适配；Ken French/AQR 已提供用户本地 CSV/ZIP、Excel、Parquet、Feather 读取入口及来源/as-of 元数据，不自动下载或调整单位。因子模型的日历对齐、官方文件校验、缓存清单、q/SY/Fung–Hsieh 组合重构仍未实现。Ken French 从 2025-01 起以 CRSP CIZ 生成美国研究收益；AQR 各数据集按自身更新频率维护。French CIZ 与 AQR 原始/更新系列必须保留各自口径和版本。

**可扩展的经典目录范围：**当前包括 Alpha158/360、GTJA191、经典动量/基本面/流动性、FF3/5/6、Carhart4、q4/q5、CH3/CH4、Pástor–Stambaugh、SY4、OpenAP 与 AQR 文件适配。下一批可锁定版本接入 French 数据库的地理市场因子与 6/25/32 组合、短/长期反转及动量组合，AQR 的 BAB、QMJ、HML Devil、Value and Momentum Everywhere、Time-Series Momentum 数据集和 DGTW 特征匹配基准。Pástor–Stambaugh 作者数据读取和暴露模型目录已接入；用日收益和成交量独立重建市场流动性创新仍需单独实现与验收。可再增加 Gu–Kelly–Xiu 样本外机器学习资产定价框架，但它属于基于特征和宏观数据的预测方法，不是固定公式库。French 官方目录包含不同市场/频率的因子、组合和断点历史；AQR 官方目录持续增加/更新研究组合，因此 connector 必须固定原始文件、版本、单位与方法，而不能把一个文件读取器标作全部实现。DGTW 等组合重建依赖点时证券/会计数据与复现规则。商业 Barra/MSCI 仅开放用户自有、合法取得的数据输入接口。研究文献不断扩张，`all` 的验收边界只能是此处登记且版本锁定的目录，不能声称穷尽所有已发表因子。

每个新增条目需携带：来源论文/代码和版本、许可状态、输入字段及点时可用约定、样本和市场范围、公式或构造步骤、预热/缺失/tie 语义、数值金标、性能基准，以及 `implemented / data-required / rights-review / ambiguous` 状态。优先顺序为：完成 Alpha158/360、GTJA191 的语义金标和性能门；WorldQuant 101 保持 `rights-review`，不公开公式内容，只有取得明确授权后才重新评估；并行补齐 `factor_model` 的 French/q/AQR/PS 本地数据契约、日历对齐和滚动暴露分析；随后按锁定版本从最小可复现信号集扩展 OpenAP 目录；最后评估商业模型的用户数据适配。不能承诺“一次实现所有文献因子”，可以承诺逐包扩大并让用户通过统一 API 直接调用可用条目。
- **v0.6.0 已发布**（2026-11-26 UTC）：tag `v0.6.0` 指向提交 `58e1d7692a8e19c616f7f5b500622ed47f5552bf`。本版为调用者自有表达式增加论文式条件表达式 `? :`、`SIGNEDPOWER`、标量窗口 `MIN` / `MAX`、样本滚动 `STDDEV` 和点分字段名兼容；没有加入或扩展 WorldQuant 公式内容。GitHub Release 含 28 个资产（含四个平台 Python wheel、Rust crate、CLI、原生安装包、多语言包及三份校验清单）；`qx-finkit 0.6.0` 已发布到 crates.io 和 PyPI。
- **v0.6.0 发布核验**：提交 `58e1d769` 的 CI、Docs Check、Python wheels、TA-Lib wheel gate、多语言跨平台、多语言发布、竞争基准及 release-readiness 聚合均通过。tag 触发的 crate、wheel、安装包、多语言资产与跨平台工作流均通过；安装包上传在 GitHub Release 创建后重跑成功。
## 1. 目标与结论

让用户通过稳定、可发现的接口直接计算 Alpha158 / Alpha360、GTJA Alpha191、经典信号、Amihud 与组合模型；每个结果可追溯到来源及输入、数值语义、缺失值、输出顺序和适用范围。WorldQuant 101 公式集不进入源码或发行物，直到取得明确再分发授权。

各库的计算对象并不相同：Alpha158 是 158 列工程特征，Alpha360 是过去 60 个交易日的 360 维原始价量输入，GTJA Alpha191 是公式化 alpha 面板，因子模型输出组合收益暴露。统一目录和调用体验，但保留各自的面板、字段和数值语义。

## 2. 初始基线代码盘点（v0.3.2，提交 `0eb584d1`）

| 库 | v0.3.2 基线状态 | 基线调用与缺口 |
|---|---|---|
| Alpha158 | **已实现 158/158**。代码含 Qlib 默认表达式，`core/tests/alpha158_parity.rs` 对照 Qlib 生成的数值金标。 | Rust `factors::builtin::factor_library("alpha158")` 和 Python `finkit.factor_library("alpha158")` 可直接调用；Python 支持单因子和整库计算。尚需将有序矩阵输出、统一目录元数据和文档契约补齐。 |
| Alpha360 | **未实现为内置库**。v0.3.2 基线只注册 `alpha158`。 | 通用特征工程组件已存在，但未找到 Qlib Alpha360 的 360 列定义、专用入口或相应金标。Qlib 定义为 CLOSE、OPEN、HIGH、LOW、VWAP、VOLUME 六组、每组最近 60 日，按当前 close / volume 归一化。 |
| WorldQuant 101 | **不纳入当前实现**；再分发权利未确认。 | 当前源码、金标、运行时目录及发行包均不包含该公式集；仅保留权利状态说明。 |

当前核心已有 `CrossSectionView`、按日期运行的横截面因子原语，以及公式/因子的横截面 JSON 合同；这些接口每次处理一行横截面，尚不等于在同一个表达式计划中同时正确处理“沿时间轴的滚动计算 + 沿资产轴的横截面计算”。通用用户表达式仍可组合这两类算子。

**历史授权状态（2026-11-30；已由 2026-12-01 决策更新）：**当时项目尚未确认再分发授权且选择暂缓公式内容。维护者后续要求恢复实验目录并附状态与移除说明；当前仍未确认授权，需继续核对授权范围、署名和发布条件。Alpha360 / Alpha158 与通用计算内核仍需保留来源及许可核对。

## 3. 交付范围

### 纳入首期

1. Alpha158：保留现有 158 个表达式和 Qlib 数值语义，补稳定的批量矩阵输出、元数据与统一文档。
2. Alpha360：新增 360 列特征集，精确复现 Qlib 字段、顺序、60 日回看、归一化和预热缺失行为。
3. WorldQuant 101：暂缓实现和公开公式内容；只有取得明确再分发授权后，才重新开展目录、语义金标和发布物审查。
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
- WorldQuant 101 当前不纳入实现；再分发授权未确认，因此不公开公式文本、编号目录、金标或可调用入口。获得明确授权后再另行制定实施和发布计划。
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

### WorldQuant 101（暂缓）

- 再分发授权未确认；按维护者要求，暂不公开公式内容，不从论文附录、Qlib 转录或其他项目复制公式进入代码和发行物。
- 获得明确授权后，重新审核公式覆盖、依赖、输入轴语义和许可范围，再独立提交实施方案。
- 按论文定义区分 `rank`（同一日期、跨证券排名）与 `ts_rank`（同一证券、跨历史时间排名）；保留 ties、NaN、无效输入、预热区间和除零处理的显式策略。禁止把 `rank` 替换为滚动 `RANK_PCT`。
- 支持二维 `time × symbols` 执行：时间序列滚动、滞后、相关、协方差、乘积、线性衰减、argmax/argmin 与横截面 rank / scale / 分组中性化可以在表达式中组合。
- 按论文把非整数回看长度向下取整；不要四舍五入。确认现有算子在最小长度、并列极值及预热行为上是否一致。
- 输入字段除 OHLCV / returns / VWAP 外，还需 `cap`、`adv{d}` 和分类字段。论文将 `adv{d}` 定义为过去 d 日平均美元成交额；若从 close × volume 推导，必须记录价格复权和成交量口径，并允许用户直接提供 dollar volume。`indneutralize` 可能需要 sector、industry、subindustry 多种分组；分组缺失时给出逐因子状态。
- 不把论文中的历史收益、生产表现或回测结论当作实现正确性的证据；本项目交付是公式计算，不承诺收益或策略表现。

## 6. 分阶段开发计划与状态

估时为单人投入的工程日，仅用于排序和容量规划；不包括授权等待、外部数据接入、跨平台发布等待。

| 阶段 | 内容 | 预计投入 | 验收门槛 / 依赖 | 当前状态 |
|---|---|---:|---|---|
| P0 来源、范围与许可披露 | 核对已纳入库的来源与发行范围；WorldQuant 101 再分发授权未确认时不公开公式内容。 | 持续 | 所有公开 ID 与实际 API 一致；来源/许可状态准确披露；投诉处理流程可执行。 | WorldQuant 101 公式、金标、目录及调用入口已从当前候选中移除；GTJA191 权利状态仍如实披露。
| P1 库目录与数据契约 | 定义 `factor_library`、`feature_set` 目录项、元数据结构、稳定输出顺序、面板和特征矩阵输入输出契约。复用现有 `FeatureMatrix`、`CrossSectionView`、FactorGraph / Formula 编译计划，先做能力差距分析。 | 2–4 天 | Rust 和 Python 能枚举库、查看描述与依赖；时间戳/证券轴错位、重复证券及输入长度不一致均报错；JSON 合同明确版本与 shape。 | Rust/Python 注册表、面板校验和 Python `factor_catalog()` 已接入；跨语言 CLI/JSON 目录发现及各家族数据合同仍需逐项核对。 |
| P2 Alpha360 特征集 | 新增 360 条 Qlib 特征定义及批量执行；优先复用 Formula/FeatureEngine 的预编译与共享执行计划，避免 360 次重复解析。 | 2–4 天 | 列数、列名和列序为 360 项；若干边界行情上与 Qlib `Alpha360DL.get_feature_config()` 输出一致；预热、零成交量、零/缺失 close 行为锁定。 | 已在 v0.3.2 发布并有 Qlib 对照验证。 |
| P3 面板因子执行内核 | 将输入作为 `time × symbols` 对齐矩阵；实现/接通二维时间算子与按日期横截面算子，支持同一 AST 内跨轴组合；补 dollar volume、cap 与多分组绑定。 | 5–10 天 | 时间算子沿时间轴执行、rank/scale/neutralize 沿资产轴执行；合成小面板可手算核对；缺失证券和分组不改变其他证券的轴位置；没有单序列 API 的静默语义变更。 | GTJA191 面板入口已接入；通用 RANK、TSRANK、INDNEUTRALIZE 的轴/并列/NaN 行为已覆盖。WorldQuant 101 公式集不纳入当前候选；特定数据源字段映射仍需按用户数据验收。 |
| P4 WorldQuant 101 | 再分发权利未确认前不实现、不公开公式内容；获得明确授权后再重新评估。 | 待授权 | 取得授权文本并确认代码/公式/金标/二进制分发范围，再做实现方案、语义核对及独立验收。 | 暂缓；当前源码、金标、运行时目录和发行包均不包含该公式集。 |
| P4G GTJA Alpha191 | 按原研报编号接入 191 项目录、依赖/算子清单及面板接口；补齐回归、递归 SELF、过滤求和等公式算子。 | 4–8 天 | 191 项完整目录逐项可运行；benchmark/amount/vwap 输入可查询；歧义、预热、NaN、并列排名与基准字段差异均记录；与独立实现按输入口径逐项对照。 | 191 项目录/API/字段派生和全目录运行已接入；Python 独立 NumPy 表达式参考器与 Rust 面板执行的 191 项全矩阵对照通过，另有 Alpha2 手算值。该对照只验证当前 manifest 的计算，不证明转录符合原研报；36 项文本差异、数据契约和来源权利审查仍待完成。随包声明不等同授权。 |
| P5 用户调用面 | 扩展 Rust/Python API；补 CLI 目录、单因子、批量和 CSV 面板入口；按既有 FFI 模式维护 JSON 合同及示例。 | 3–6 天 | 用户不需自建 AST；名字、单序列/面板要求与输入形状可查询；Rust/Python/CLI 行为一致。 | Rust/Python 已枚举当前内置库并提供面板执行；经典模型目录和多个本地/可选数据适配器已接入。WorldQuant 101 不注册为可调用库。CLI 对全部库的枚举、逐家族 Rust/Python 数值合同和干净安装示例仍需收口。 |
| P6 金标、完整性和性能门 | Alpha158 延用 Qlib numeric golden；Alpha360 增加 Qlib 特征金标；GTJA 使用独立数值样例与语义审计；其他目录另立门禁。 | 3–6 天 | 所有差异逐项记录；分开报告覆盖率和完整数据可计算率；基准不引入未来数据；回归现有入口。 | Alpha360 固定 Qlib 提交的运行时核验通过。GTJA 使用独立参考和字段口径审计；WorldQuant 101 金标已随公式目录从当前候选移除。Linux 严格 TA-Lib 门禁仍是发布条件。其他经典库按数据源契约和固定面板吞吐门禁验收。 |
| P7 发布和文档 | 更新 Rust/Python/CLI/API 文档、示例、生成 API 文档和变更日志；检查各目标发行包与来源声明。 | 2–4 天 | 计划纳入的目录在发行包可发现；干净安装示例可运行；逐式正确性和 TA-Lib 严格性能门通过。 | v0.7.0 内容、变更日志、中英文安装说明和权利声明已更新；上一完整 head 的 Rust workspace、CLI、Python wheel、多语言与文档工作流通过。Linux 严格性能门失败；最新 RVI 源码候选需重新跑提交级工作流，未打 tag 或发布。OpenAP/JKP/French/AQR 等本地文件 schema 仍需按上游版本逐项验收。 |
| P8 经典统计/条件因子估计器 | 已实现 Connor–Korajczyk 风格 APT 主成分估计和 Kelly–Pruitt–Su IPCA；与观测因子回报上的 OLS 暴露拟合分开。 | 已落地首版 | Rust/Python API；APT 完整日期行掩码与小维度 Gram 矩阵；IPCA 逐点掩码、交替最小二乘、单位协方差因子归一化；合成低秩/条件因子恢复及缺失值测试通过。固定论文样本参考值、因子数选择、样本外切分和大规模 T×N×K 性能/内存基准仍待补齐。 |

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

Alpha158 / Alpha360 已交付项与 GTJA191 面板目录分别验收；WorldQuant 101 因授权未确认而暂缓：

- [x] Alpha158 批量矩阵 API 可从 Rust、Python、CLI 调用，158 列顺序沿用已有 Qlib 表达式顺序，并复用现有数值金标。
- [x] Alpha360 输出 360 列，Qlib 字段顺序、滞后、归一化、NaN 预热在 Rust/Python/CLI 接口间一致。
- [x] 已发布并验证 v0.3.2 的 crates.io、PyPI、GitHub Release 和跨平台工件。
- [x] WQ101 权利处理：公式源、金标、目录和调用入口从当前候选移除；不公开公式内容，取得明确授权后再评估。
- [x] 通用面板执行内核：同一表达式组合按时间滚动和按日期横截面算子；Rust、Python、CLI 和 `factor.panel.v1` JSON 入口已实现，测试验证轴顺序及缺失输入行为。
- [x] v0.4.0：通用面板接口已发布；GitHub Release、crates.io、PyPI、28 个工件及发布工作流已核验。本版不加入新的 WorldQuant 公式文本。
- [x] v0.5.0：Rust/Python 用户表达式库及 CLI JSON manifest 已发布；同提交发布门禁、crates.io、PyPI 四平台 wheel、GitHub Release 28 个工件和三个 checksum 清单均已核验。本版不包含完整 WorldQuant 公式文本。

当前可发布实现与剩余验收分开记录；WorldQuant 101 公式集不在源码或发行物中：

- [x] GTJA Alpha191：191 个编号均在实验目录和面板 API 中可发现、可执行。
- [x] GTJA Alpha191：191 条公式与独立 NumPy 表达式参考器逐项对照通过；见 Python 测试 `test_every_formula_matches_the_independent_numpy_reference`。
- [ ] GTJA Alpha191：研报转录差异/公式歧义裁决、供应商数据口径与再分发权利审查尚未完成。NumPy 对照使用同一公式 manifest，不作为源文转录正确性的证据。
- [x] 通用横截面算子：`RANK` 日期内跨证券运算、`TSRANK` 证券内跨日期运算，ties/NaN/分组边界已有回归。
- [x] 当前纳入目录的输入契约：Alpha158/360 与 GTJA191 的面板轴、OHLCV/VWAP、`RET` 与 amount 派生、benchmark 和宏观因子字段及逐公式依赖均可查询或见各库文档。WorldQuant 专属 `adv{d}`、cap、`IndClass` 未纳入当前发行范围。
- [x] API：Rust、Python、CLI 具有一行获取库/特征集并计算的示例；名字、依赖和 shape 可查询；Python 单序列 `evaluate_all` 严格全量并报告逐因子缺项，部分计算显式命名为 `evaluate_available`；面板批量入口缺字段时返回错误，不静默丢因子。Linux wheel 独立安装/测试、Python stub 检查、Rust workspace 编译、Factor research correctness/SSOT 均通过。
- [x] 跨语言：Rust/Python/CLI 共享核心目录与公式实现；`factor.panel.v1` 固定 `schema_version`、`time × symbols` 行序、row-major 展平和 JSON null ↔ NaN 语义，并有合同回归。
- [x] 权利状态披露：WorldQuant 101 再分发许可未确认，故当前候选不包含公式集；GTJA 权利状态见 [GTJA191 声明](NOTICE-GTJA-ALPHA191.md)。
- [x] 研究边界：目录实现只计算特征/因子值；文档不声称复现论文收益、实盘能力或回测，也不承诺未来收益。

## 11. 当前分支完成度快照（2026-12-03）

当前分支为 `codex/factor-libraries-v0.7.0-sanitized`，工作基线提交为 `0ab0abdc`。Alpha158/360、191 项 GTJA 实验目录、经典单证券特征、因子模型目录和多类本地数据适配器已在代码中；各库的精确调用形态、数据/版本边界和“可计算”与“可读取”状态见[经典库接入目录](CLASSIC_FACTOR_LIBRARIES_2026-11.md)。该目录把“全部”限定为有固定来源、版本和验收合同的公开 catalog，不宣称穷尽所有论文。WorldQuant 101 公式、金标和 catalog 不进入当前源码或发行物；没有授权时的声明不视为许可证。

性能方面，最新已验收 Linux wheel 20 轮完整 603 项 TA-Lib 门禁有 129 个中位案例慢（1K/100K/1M 为 51/28/50），涉及 70 个 API；0 API 错误、0 parity 失败，Finkit/TA-Lib 延迟比几何平均 1.4772×。独立 160 项公式/核心 20 轮门禁有 23 个中位案例慢（7 个公式、16 个指标，涉及 10 个 API），0 错误/差异，延迟比几何平均 1.3054×。FOSC 倒数外提经反序配对及门禁后隔离复测，在三档专项均快于 TA-Lib；短目标全量门中的 FOSC@1M 为 0.876×，与隔离复测不一致，保留为测量方差事项。见[FOSC 性能与门禁复核](reports/talib-fosc-divide-hoist-2026-12-03.md)与[最新 20 轮门禁](reports/talib-full-restored-current-20round-2026-12-03.md)。GTJA191 的 191 条 manifest 逐式 NumPy 数值执行对照已通过；来源转录裁决、数据合同和权利审核仍未完成。两个严格速度门仍未通过；提交级跨平台发布验证也未完成。

2026-12-03 另将公式层单列 Heikin-Ashi 调用改为按需计算：`HA`/`HA_CLOSE` 复用 AVGPRICE，`HA_OPEN/HIGH/LOW` 各仅分配所请求的一列；旧式 `HEIKIN_ASHI` 收盘公式也复用 AVGPRICE。数值验证覆盖 NaN 间断恢复和 TA-Lib 0.8.1 公式金标，Python 四输出公开 API 安装 wheel parity 通过。该项尚无独立公式层耗时测量，也不改变全量门禁比较的 `ha()` 四输出原始 API。详见[单列公式报告](reports/ha-formula-single-column-kernels-2026-12-03.md)。

**发布状态：v0.7.0 尚未打 tag、未创建 GitHub Release、未发布到 crates.io 或 PyPI。**先完成 GTJA 逐式验收与来源审核、所有计划内 adapter 的源文件 schema fixtures、完整 Rust/Python/CLI 回归、Linux TA-Lib 逐项性能门及跨平台 release-readiness；任一门槛失败都继续迭代，不以几何平均或免责声明代替通过。

## 9. 来源

- Kakushadze, Z. (2015), *101 Formulaic Alphas*, arXiv:1601.00991：论文 Appendix A 列出 101 个编号、算子定义和输入数据；Appendix B 说明公式/代码权利归属。 [论文页面](https://arxiv.org/abs/1601.00991) · [PDF](https://arxiv.org/pdf/1601.00991)
- Microsoft Qlib `qlib/contrib/data/loader.py`：Alpha360DL、Alpha158DL 字段表达式与顺序。 [源文件](https://github.com/microsoft/qlib/blob/main/qlib/contrib/data/loader.py)
- Microsoft Qlib `qlib/contrib/data/handler.py`：Alpha360、Alpha158 handler 如何组合 feature loader 和 label。 [源文件](https://github.com/microsoft/qlib/blob/main/qlib/contrib/data/handler.py)
- 国泰君安李辰、刘富兵（2017），《基于短周期价量特征的多因子选股体系——数量化专题之九十三》：GTJA191 候选来源；此处链接为公开流传的研报 PDF 副本，须核验来源和再利用权限。 [PDF 副本](https://guorn.com/static/upload/file/3/134065454575605.pdf)
- Piotroski, J. D. (2000), *Value Investing: The Use of Historical Financial Statement Information to Separate Winners from Losers*：九项财务信号构成 F-score 的来源；Finkit 输入使用已按统一资产基数计算并按披露日对齐的当期/前期比率。 [论文 PDF](https://www.ivey.uwo.ca/media/3775523/value_investing_the_use_of_historical_financial_statement_information.pdf)
- Kenneth French Data Library：官方提供 Fama/French 三因子、五因子、动量及相关组合收益；该页注明自 2025-01 起使用 CRSP CIZ 格式生成美国研究收益，并保留历史档案，connector 必须记录所读版本。 [官方数据页](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html) · [因子构造说明](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library/f-f_factors.html)
- Carhart (1997), *On Persistence in Mutual Fund Performance*：四因子基金表现模型来源。 [DOI](https://doi.org/10.1111/j.1540-6261.1997.tb03808.x)
- Hou, Xue, Zhang, *Digesting Anomalies: An Investment Approach*：q-factor 模型来源；官方数据文档记录组合形成和会计字段口径。 [论文/研究页](https://global-q.org/) · [技术数据说明](https://global-q.org/uploads/1/2/2/6/122679606/factorstd_2020june.pdf)
- Chen and Zimmermann, *Open Source Cross-Sectional Asset Pricing*：学术信号与测试资产复现库；项目数据页记录 2026-10 发布迁移到 CRSP CIZ 与 Hugging Face，信号定义也持续修订，需锁定 release tag。 [项目与更新页](https://www.openassetpricing.com/) · [官方代码说明](https://www.openassetpricing.com/code/)
- Chen and Zimmermann (2022), *Open Source Cross-Sectional Asset Pricing*：论文报告 319 项公司特征及相应复现设计。 [论文 PDF](https://cfr.ivo-welch.info/published/papers/chen2021open.pdf) · [Federal Reserve 论文与材料页](https://www.federalreserve.gov/econres/feds/open-source-cross-sectional-asset-pricing.htm)
- Stambaugh and Yuan (2017), *Mispricing Factors*：由市场、规模和两类聚合 mispricing 组合构成的四因子模型。 [论文页面](https://papers.ssrn.com/abstract=2626701)
- AQR Data Sets：QMJ、BAB、HML Devil、Value and Momentum Everywhere、动量等研究组合；数据页按月/日更新，索引日期需要在 connector 元数据中锁定，各数据集分别核验其方法和使用条款。 [官方数据目录](https://www.aqr.com/insights/datasets)
- MSCI Barra Equity Factor Models：商业风险/因子暴露模型。可接入用户获准取得的暴露、收益和风险矩阵；不得把商业模型数据或专有定义打包进 Finkit。 [模型目录](https://www.msci.com/data-and-analytics/factor-investing/equity-factor-models) · [MSCI 许可说明](https://ir.msci.com/node/19191)
- 本地现状：本计划“最新代码盘点”中的路径与测试均指向基线提交 `0eb584d1`。

## 10. 性能优化工作日志

- **MASSI 稳态循环拆分（2026-12-03，工作区候选）**：将播种/预热段与稳态段分开，避免每行重复判断 warm-up 边界。Linux x86_64 20 轮交错配对、每轮目标 100ms，100K 两个 block 相对原 wheel 分别快 4.9%/5.9%；1M 快 9.0%/1.2%，波动较大；1K 无稳定变化。四次运行均 0 API/parity 错误。仍低于 TA-Lib 的严格逐项门槛；当前源码全量门禁待重跑。见[性能报告及原始数据](reports/talib-massi-split-loop-2026-12-03.md)。
- **MASSI 后全量 Linux 门禁（2026-12-03）**：当前候选 603 案例有 138 项慢（1K/100K/1M 为 51/34/53），覆盖 77 个 API；0 API 错误、0 parity 失败，几何平均 1.47765×。MASSI 100K 接近门槛、1M 中位数仅略高于 TA-Lib 且轮次胜出只有 10/20；整库门禁仍失败。见[逐项门禁报告](reports/talib-full-after-massi-split-2026-12-03.md)和[原始 JSON](reports/talib-full-after-massi-split-2026-12-03.json)。
- **ERI 单遍有限值校验（2026-12-03，当前工作区候选）**：移除对 `close` 的整数组预扫描，将首个非有限值检查并入 EMA 种子和递推。NaN/无穷值索引回归通过；Linux 30 轮长采样、反向顺序两组对照均保持 parity，1K/100K/1M 相对改前 Finkit 中位耗时分别下降 1.7%–4.8%、5.6%–9.0%、7.9%–12.6%。ERI@1M 仍未超过 TA-Lib；当前全量门禁有 145/603 项慢。见[ERI 性能报告及原始数据](reports/talib-eri-single-scan-2026-12-03.md)。
- **ERI 优化后全量 Linux 门禁（2026-12-03）**：最新 wheel 的 603 项中有 145 项慢于 TA-Lib（1K/100K/1M 为 54/33/58），覆盖 75 个 API；0 API/parity 失败，几何平均 1.46034×。ERI@1M 仍是慢项，整库严格门未通过。前后相邻完整门测得 138 与 145 个慢项，逐项变化应结合重点 API 长采样判断。见[逐项门禁报告](reports/talib-full-after-eri-single-scan-2026-12-03.md)和[原始 JSON](reports/talib-full-after-eri-single-scan-2026-12-03.json)。

- **MINMAX 30 期并行优化（2026-12-01）**：在百万行输入使用两个现有 AVX2 极值核并行执行，20 轮配对延迟降低 37.8%（20/20 轮更快），但仍约为 TA-Lib 的 0.80×。TRANGE 输出缓冲与 Heikin-Ashi SIMD guard 两项试验收益不稳定，均已撤回；报告已归档。
- **ZLEMA 性能优化（2026-12-01）**：分配型 API 只初始化 NaN 预热区，省去先填 NaN 再覆盖有效值的整段写入；20 轮配对 1K/100K/1M 分别快 3.9%/5.4%/16.9%，无数值偏差。虽然保留的候选仍慢于 TA-Lib，进一步热点优化列入性能慢项。见[性能报告](reports/talib-zlema-warmup-only-optimization-2026-12-01.md)。
- **ZLEMA FMA 递推（2026-12-01）**：为长稳态区加入硬件 FMA 快路，并将最小规模阈值调至 256 个输出点；配对 20 轮中 1K/100K/1M 分别降时 16.2%/21.8%/20.4%（100K 与 1M 各 20/20 轮获胜），数值与 TA-Lib parity 通过。仍有规模慢于 TA-Lib，尚未通过全门禁。见[优化报告](reports/talib-zlema-fma-optimization-2026-12-01.md)。
- **EFI FMA 递推（2026-12-01）**：长输入的 Force Index EMA 改用 FMA 快路，20 轮配对 1K/100K/1M 降时 15.3%/21.0%/19.3%，0 API 错误和 parity 失败；仍需缩小 1K、1M 与 TA-Lib 的差距。见[优化报告](reports/talib-efi-fma-optimization-2026-12-01.md)。
- **最新整库诊断（2026-12-01；ZLEMA/EFI FMA 后）**：603 条单轮观测中 187 条慢于 TA-Lib（按 1K/100K/1M 为 80/45/62），0 API 错误、0 parity 失败，几何均值 1.3903×。该数据仅定位慢项；最新源码尚无完整多轮逐项门禁，性能未达成前不得发布 v0.7.0。详见[全量诊断](reports/talib-after-zlema-efi-fma-diagnostic-2026-12-01.md)。
- **MACD FMA 试验（2026-12-01）**：为三条 EMA 递推加入专用 FMA kernel，20 轮每档仅 10–11 轮更快且中位收益很小，虽 0 parity 失败仍撤回；保留现有融合实现。记录见[拒绝报告](reports/talib-macd-fma-rejected-2026-12-01.md)。
- **TSI FMA 递推（2026-12-01）**：两组 momentum/absolute-momentum EMA 对长稳态区改用 FMA 快路；20 轮配对 1K/100K/1M 分别降时 20.1%/27.2%/24.9%，每档 19/20 轮更快，0 API/parity 错误。仍须继续优化至严格逐项超过 TA-Lib。见[优化报告](reports/talib-tsi-fma-optimization-2026-12-01.md)。
- **TSI FMA 后全量诊断（2026-12-01）**：603 个 API/规模观测中 190 项单轮慢于 TA-Lib，按 1K/100K/1M 为 83/44/63；0 API/parity 错误。该单轮数据受计时噪声影响，仅定位慢项，严格全项性能门禁仍未通过；见[当前诊断](reports/talib-after-zlema-efi-tsi-fma-diagnostic-2026-12-01.md)。
- **MASSI FMA 递推（2026-12-01）**：两级 EMA 改用长序列 FMA 特化，20 轮配对在 1K/100K/1M 降时 8.0%/21.3%/12.8%，每档 16–18/20 轮更快，0 API/parity 错误；仍需超过 TA-Lib。见[优化报告](reports/talib-massi-fma-optimization-2026-12-01.md)。
- **MASSI FMA 后最新整库诊断（2026-12-01）**：603 个单轮观测有 184 项慢于 TA-Lib（1K/100K/1M：84/43/57），0 API 错误、0 parity 失败，几何均值 1.3817×。这是慢项定位数据，最新源码仍未完成并通过 20 轮全量门禁；暂不发布。详见[诊断报告](reports/talib-after-massi-fma-diagnostic-2026-12-01.md)。

- **TYPPRICE AVX2 reciprocal trial rejected (2026-12-01)**：除以 3 改为乘预计算倒数后，1K/100K/1M 中位延迟降 6.4%/6.2%/3.1%，但后两档仅 12/20 轮获胜且 1M 仍只有 TA-Lib 的 0.907×；虽 0 parity 失败，稳定性不足，已撤回。见[拒绝报告](reports/talib-typprice-recip-rejected-2026-12-01.md)。
- **Alpha 因子面板验证补强（2026-12-01）**：新增横截面 `RANK` 并列平均/NaN 忽略/逐日分组、滚动 `TSRANK` 并列平均，以及 `INDNEUTRALIZE` 逐日去均值/缺组传播三项手算回归，3/3 通过。为 WQ101 新增 520×8 面板全目录执行测试，101/101 条可执行且非全 NaN，并对 Alpha101 加手算值断言；GTJA191 仍为 191/191 可执行烟测和 Alpha2 手算。Rust WQ/GTJA 集成测试共 7/7 通过；Python 因子库测试 29/29 通过，其中候选 wheel 的 WQ101/GTJA191 全目录面板调用覆盖 101/191 项输出 shape/非全 NaN，并核对 Alpha101 手算值。以上提升了输入契约和算子语义覆盖，但不等同 101/191 条逐式独立数值金标，P6 仍未完成。

- **发布前回归（2026-12-01）**：`cargo test --offline -p qx-finkit --no-fail-fast` 退出码 0，68 个测试目标共 4,338 passed、0 failed、9 ignored；候选 wheel 上 `pytest -q ffi/python-binding/tests/test_factor_library.py` 为 29/29 通过。该回归不替代 WQ101/GTJA191 逐式独立金标，也不代表 TA-Lib 全项性能门通过。

- **SIMD 扫描前全量严格门禁（2026-12-01，历史基线）**：撤回 ADOSC 全有效分支后的 Linux x86_64 release wheel 完成 20 轮复测。公式/核心 160 项×20 共 3,200 观测，41/160 项慢，几何平均 1.258563×；全量公开重叠 201 API×1K/100K/1M 共 12,060 观测，175/603 项慢（81/38/56），几何平均 1.415053×。两组均 0 API 错误、0 parity 失败，但逐项性能门未通过，v0.7.0 不发布。最慢包括 HA@1M 0.511×、SUPERTREND@1K/100K/1M 0.533×/0.617×/0.619×、ERI@1M 0.588×、RVI@1K/100K/1M 0.635×/0.681×/0.684×；公式/核心重项为 ATR14、KAMA20、MACD。完整数据见[当前 TA-Lib 全量复核](reports/talib-current-final-analysis-20-2026-12-01.md)。
- **SIMD 非有限值扫描（2026-12-01）**：MACD/KAMA 的基线 wheel 与候选 wheel 在 1K/100K/1M 交替配对 20 轮，0 API 错误、0 parity 失败。MACD 中位延迟分别降低 6.2%/3.8%/3.1%，1K 为 20/20 轮更快；KAMA 分别约降 0.1%/0.2%/0.7%（公式）和 0.9%/0.9%/反增 0.4%（指标），收益小且含噪声。保留该改动，MACD 计为稳定收益，KAMA 不计入确认收益；它们仍未超过 TA-Lib。配对数据见[报告](reports/talib-finite-scan-simd-paired-20-2026-12-01.md)。

- **Coppock 输入预检拆分试验（2026-12-01，已撤回）**：20 轮配对在 1K/100K/1M 分别为 0.5% 快（11/20）、1.9% 快（18/20）、0.8% 慢（8/20），0 API/parity 失败，但收益仅集中于 100K 且三档仍慢于 TA-Lib；撤回索引预检改动，保留原有防护和原始测量。见[拒绝报告](reports/talib-coppock-preflight-rejected-2026-12-01.md)。
- **SIMD 扫描后全量严格门禁（2026-12-01）**：完整 20 轮门禁覆盖核心/公式 160 项和全量 603 项。慢项分别为 40/160（1K/10K/100K/1M: 19/7/7/7）与 170/603（1K/100K/1M: 82/34/54），0 API 错误、0 parity 失败，几何均值 1.27155×/1.42416×。逐项性能门仍未通过，暂不发布 v0.7.0。详见[复核报告](reports/talib-after-finite-scan-final-analysis-20-2026-12-01.md)。

- **ATR 重复参数校验去重（2026-12-01，已撤回）**：20 轮配对覆盖指标与编译公式、1K/10K/100K/1M。各项变化约 -0.5% 到 +1.8%，方向不一致，公式 1M 回退；0 API/parity 失败但无稳定收益，恢复原实现。见[拒绝报告](reports/talib-atr-validation-dedup-rejected-2026-12-01.md)。

- **KAMA FMA 递推试验（2026-12-01，已撤回）**：20 轮配对覆盖指标/公式和 1K/10K/100K/1M。多数变化低于 1%，胜出轮数无一致性，指标 1M 回退 1.0%；0 API/parity 失败，但没有跨路径、跨规模的稳定收益，移除 FMA 辅助内核。见[拒绝报告](reports/talib-kama-fma-rejected-2026-12-01.md)。

- **MACD 预热循环拆分（2026-12-01，已撤回）**：20 轮配对在 1K/10K/100K/1M 仅 13/20、6/20、9/20、10/20 轮更快；10K/100K 中位延迟回退，0 API/parity 失败但没有稳定收益，恢复原融合循环。见[拒绝报告](reports/talib-macd-split-loop-rejected-2026-12-01.md)。
- **WCLPRICE AVX2+FMA（2026-12-01）**：20 轮配对 1K 基本持平、100K/1M 降时 2.1%/4.0%，15/20 和 14/20 轮更快，0 API/parity 错误；Rust 指定测试 2/2 通过。保留此中长输入优化，但三档仍慢于 TA-Lib，完整严格门尚未重跑。见[报告](reports/talib-wclprice-fma-optimization-2026-12-01.md)。
- **ATR14 AVX2 True Range（2026-12-01，已接纳）**：四条 True Range 并行计算，Wilder FMA 递推保持行序。Rust NaN/尾部专项测试 1/1 通过；indicator 与 formula 两路径的 1K/100K/1M 配对中位延迟降低 5.5%–14.5%，每案例 16–20/20 轮快于改前基线；对照 TA-Lib 为 3.359×–6.504×，0 API/parity 失败。此项不替代全量严格门禁，发布候选仍需重跑全套 20 轮。见[ATR 配对报告](reports/talib-atr-avx2-steady-paired-20-2026-12-01.md)及[逐轮机器数据](reports/talib-atr-avx2-trial-paired-20-2026-12-01/summary.json)。
- **ATR 优化后全量 TA-Lib 20 轮严格复核（2026-12-01，Windows 11 AMD64，TA-Lib 0.8.1）**：公式/核心组 160 案例、3,200 观测，0 API 错误、0 parity 失败、几何均值 1.878744×，仍有 15/160 个慢案例；公开同名 API 组 603 案例、12,060 观测，0 API 错误、0 parity 失败、几何均值 1.798471×，仍有 71/603 个慢案例（1K/100K/1M 分别 66/3/2）。慢项高度集中于 1K 短数组；当前严格门禁仍失败，不发布。ATR/NATR 在所有公开重叠规模均为 20/20 轮快于 TA-Lib。环境、每轮记录、逐案例慢项见[核心/公式汇总](reports/talib-atr-avx2-full-gate-ta081-fixed-20-2026-12-01/release-formula-core/summary.md)与[全量 API 汇总](reports/talib-atr-avx2-full-gate-ta081-fixed-20-2026-12-01/all-current-public-overlap/summary.md)。
- **MEDPRICE 原生直写绑定（2026-12-01，已拒绝）**：让公开 Rust/Python 绑定直接调用 `medprice_into` 填写返回缓冲。20 轮配对在 1K 几乎持平但略慢，100K 仅 10/20 轮更快，1M 中位收益约 2.1% 且 12/20 轮更快；0 API 错误、0 parity 失败。已撤回；详细结果见[拒绝报告](reports/talib-medprice-into-rejected-2026-12-01.md)及[逐轮数据](reports/talib-medprice-into-paired-20-2026-12-01/summary.json)。

- **MEDPRICE direct NumPy ownership binding (2026-12-01, rejected)**: 20-round paired medians changed -0.03% / -1.50% / -3.52% at 1K/100K/1M, with 10/20, 9/20, and 6/20 candidate wins; 0 API/parity errors. Reverted the generated-binding and generator changes because direct buffer ownership did not yield a stable gain. See [rejection report](reports/talib-medprice-direct-rejected-2026-12-01.md) and [raw result](reports/talib-medprice-direct-paired-20-2026-12-01/summary.json).

- **Python facade short-array dispatch (2026-12-01, matched-core optimization accepted)**: replaced the hot-path variadic exception wrapper with an import-time signature-specialized facade while preserving exception mapping and NumPy conversion behavior. A 20-round wrapper-only comparison on the same native extension binary (15 APIs × 1K/100K/1M) had 0 API/parity errors. Median latency reductions across APIs were 13.94% at 1K (15/15 lower; each won at least 18/20 rounds), 1.28% at 100K (14/15 lower), and 0.67% at 1M (8/15 lower). Selected 1K calls remain slower than TA-Lib; this is not a release-gate pass. See [matched-binary report](reports/talib-signature-wrapper-matched-core-paired-20-2026-12-01.md), [machine data](reports/talib-signature-wrapper-matched-core-paired-20-2026-12-01/summary.json), and [optimization notes](reports/talib-signature-wrapper-optimization-2026-12-01.md).
- **Full paired public-overlap gate for the current candidate (2026-12-01)**: completed 201 shared APIs × 3 sizes × 20 paired rounds (12,060 observations), with 0 API errors and 0 parity failures. The current candidate has 54/603 TA-Lib-slower medians; by size the counts are 50/201 at 1K and 2/201 at each of 100K/1M. Geometric mean speedup is 1.8431×. The comparison baseline uses a different native extension hash, so its 72/603 slow count and 1.30% median paired delta are end-to-end context, not an isolated wrapper result. The current candidate strict gate still fails and v0.7.0 remains unreleased. See [full comparison report](reports/talib-signature-wrapper-full-gate-paired-20-2026-12-01.md) and the [machine summary](reports/talib-signature-wrapper-full-gate-paired-20-2026-12-01/summary.json).
- **Matched-binary release-core gate after wrapper specialization (2026-12-01)**: completed 32 formula and 128 indicator cases × 4 sizes × 20 paired rounds (3,200 observations per side) using TA-Lib 0.8.1 and identical Finkit extension SHA-256 on both wrapper variants. There were 0 API errors and 0 parity failures. The current candidate has 11/160 medians slower than TA-Lib (1K/10K/100K/1M: 9/1/1/0); geometric mean speedup is 1.8997×. The strict release gate still fails. See [matched-binary report](reports/talib-signature-wrapper-release-core-paired-20-2026-12-01.md) and [machine summary](reports/talib-signature-wrapper-release-core-matched-paired-20-2026-12-01/summary.json). An earlier attempted run used system TA-Lib 0.6.8 and was rejected; only this locked 0.8.1 run is valid.

- **Classic academic dataset adapters (2026-12-01)**: in addition to HXZ q/q5 and China Global-q local readers, added `load_goyal_welch_predictors()` for vintage-pinned aggregate market-premium predictor tables and `load_dgtw_dataset()` for caller-supplied benchmark returns, portfolio assignments, breakpoints, or cell counts. Dataset connectors are now exposed through `factor_catalog()` with source/access-condition metadata. No upstream data is downloaded or bundled. The fresh candidate extension plus current Python package passed `test_factor_data.py` and `test_factor_library.py` (46 passed), the dynamic Python stub contract, Python bytecode compilation, binding sync check (78/78), `cargo fmt --all -- --check`, and `git diff --check`. Fixtures verify adapter contracts but do not replace schema comparison against every official source file.
- **AQR named dataset contracts (2026-12-04)**: added `load_aqr_factor_data()` and official-source IDs for BAB daily/monthly, QMJ daily/monthly, HML Devil daily, VME monthly, TSMOM monthly, Momentum Indices monthly, Century of Factor Premia monthly, and Commodities for the Long Run monthly. Callers pin vintage, frequency, and source units; values and date/column semantics are preserved. Metadata states these are research/hypothetical portfolio series, and the Momentum Indices entry records its AQR/S&P rights note. Generic `load_aqr_dataset()` remains compatible. Official-file schema fixtures and per-series market conventions remain outstanding.
- **ATR zero-range SIMD normalization trial (2026-12-04, rejected)**: removing zero-range lanes from the AVX2 scalar-fallback mask produced no stable benefit. Forty paired rounds across formula/indicator paths and four lengths had 0 API/parity failures, but only 13–23/40 candidate wins and paired latency changes between 0.96% slower and 0.46% faster. Source restored; see [ATR trial report](reports/talib-atr-zero-range-normalize-rejected-paired-40-2026-12-04.md) and its raw data.
- **Classic library inventory expansion (2026-12-01)**: the catalog plan explicitly covers Welch–Goyal market-premium predictors, DGTW characteristic benchmark portfolios, public Ken French research-portfolio families, AQR cross-asset/commodity series, and fixed-income factors alongside OpenAP/JKP/HXZ and anomaly-zoo catalogs. These are separate market time-series predictors, published benchmark/portfolio returns, or asset-class model adapters; they are not interchangeable single-stock formula libraries. The full candidate catalog and official source links are in [classic factor libraries](CLASSIC_FACTOR_LIBRARIES_2026-11.md); each source still needs schema/revision pins, licensing review, official-file fixtures, and acceptance work before it can be called completely integrated.

## 2026-12-02 Linux 严格门禁复核与发布阻塞

当前分支提交 `55907b7ddcebd5acf7de53e37b437b5cee54a60a` 的 Linux x86_64 安装 wheel 20 轮门禁有 **140/603** 个公开 TA-Lib 重叠案例、**30/160** 个核心/代表公式案例的中位速度比低于 1.0；几何平均分别为 1.5133× 和 1.3248×，但不替代逐项门槛。所有 763 个案例均为 0 API 错误、0 parity 失败。公开 API 慢项集中于 KAMA、MASSI、WCLPRICE、HMA、PERCENTRANK、EFI、PVO、RMA、RVI、SAR、CMF 及蜡烛形态等；最低观测为 HA@1M 0.470×、CVI@1K 0.606×、SUPERTREND@1K 0.612×。核心层重复慢项为 ATR14（公式 4/4 尺寸、指标 4/4）、KAMA20（公式与指标各 4/4）和 SAR（4/4）；其次是短输入 RSI/STD/DEMA/TEMA/BBANDS、MACD 及 TRANGE。逐项数据和门槛环境见[Linux `55907b7` 20 轮报告](reports/talib-pr-head-55907b7-linux-gate-20-2026-12-02.md)。

此前 Windows 20 轮 R27 核心/公式组 160 项没有慢于 TA-Lib 的案例，但它与 Linux runner 在 CPU、平台和编译环境上不同，不能据此宣告发布通过。下一轮优化按“Linux 慢项家族 → 语义保持的最小实现变更 → parity/回归 → 同环境 20 轮配对 → 全量严格门禁”执行；不接受只改善几何平均却遗留逐项慢项的候选，也不通过放宽门槛解决失败。

同一 PR 的 `Test (core)` 另发现短序列上 `STD10` 应产生全 NaN 预热结果，却因低层 rolling helper 拒绝 period 大于输入长度而返回错误。当前工作树已在统一公式分发层把此情况规范为全 NaN，并加强 `strict_batch_reports_missing_inputs_and_available_batch_is_explicit` 回归断言；本机 Cargo 由于隔离依赖源缺少 `ahash 0.8.12` 未能启动该测试，仍需 CI 验证。相关修改与上述性能问题分别跟踪；新版本发布前必须修复 CI，并通过同一提交的 Linux 20 轮逐项门禁、跨平台 wheel/绑定合同及 release-readiness 聚合。当前 TA-Lib 性能门失败，因此尚未发布。

早期绑定候选仍保留历史依据：少于 4,096 个输入值时，只在 11 个有短数组收益证据的入口避免 GIL 切换；Windows 20 轮配对在 1K 时 10/11 个中位数更快，跨案例平均延迟降低 2.15%，但只有 4/11 达到至少 15/20 轮胜出；10K 平均变化为 -0.08%。RVI 长数组快路径 Windows 配对使 10K/100K/1M 中位延迟降低 8.3%/9.3%/7.4%，0 API/parity 错误，相关 10 项 Rust 测试通过。这些结果只能作为平台内候选证据，不能替代当前 Linux 全量门。见[GIL 阈值报告](reports/talib-compat-gil-threshold-2026-12-02.md)、[RVI 配对报告](reports/talib-rvi-finite-loop-fast-path-2026-12-02.md)、[Linux `4580d56d` 历史门禁](reports/talib-pr-head-4580d56-linux-gate-20-2026-12-02.md)与[Linux `55907b7` 当前门禁](reports/talib-pr-head-55907b7-linux-gate-20-2026-12-02.md)。

## 2026-12-03 Heikin-Ashi 直接输出试验（拒绝）

尝试在 AVX2 四行分块中把 `ha_open` 从临时栈数组直接写入最终输出。Release 定向 Rust 测试 10 项通过，Linux 安装 wheel 配对共两轮、每轮 30 次，数值及 NaN 掩码完全一致；但候选 1K/100K/1M 延迟两轮均高于基线，1M 分别慢 2.6% 与 1.4%。代码已撤回。完整测试环境、数据、wheel 哈希见[拒绝报告](reports/talib-ha-direct-output-rejected-2026-12-03.md)。

## 2026-12-03 CDLMORNINGSTAR 环形窗口试验（拒绝）

将 10-bar 实体均值的三个重叠窗口放入 12 格环，省去临时实体数组及全数组有限值预扫描。4,096 行参考对照、NaN/Inf 回退、release 定向用例与 TA-Lib 全指标金标均通过，但 Linux 安装 wheel 40 轮配对显示 1K/10K/100K 分别慢 9.3%/19.7%/12.4%，只有 1M 快 14.5%；四档候选仍全部慢于 TA-Lib。该改写已撤回；不纳入候选版本。详见[拒绝报告](reports/talib-cdl-morningstar-ring-rejected-paired-40-2026-12-03.md)及[逐轮汇总](../.codex-dist-perf/linux-cdl-morningstar-paired40/results/summary.json)。

## 2026-12-03 CDLSPINNINGTOP 游标试验（拒绝）

将固定 10-bar 实体窗口的 `i % 10` 改为环形游标。release 定向测试和 TA-Lib 全指标金标通过；40 轮配对在 1K/10K/100K 分别快 3.4%/4.1%/3.6%，但 1M 慢 1.3%、仅 23/40 轮胜出。四档中位仍快于 TA-Lib，不过当前基线 1M 已快 1.6%，候选只快 0.4%，且相对基线退化；故恢复原循环。详见[拒绝报告](reports/talib-cdl-spinningtop-ring-cursor-rejected-paired-40-2026-12-03.md)与[逐轮汇总](../.codex-dist-perf/linux-cdl-spinningtop-paired40/results/summary.json)。

## 2026-12-03 T3 FMA 稳态尾循环（保留）

在全部六级 EMA 完成种子后的稳定尾部，增加 x86_64 FMA 运行时专用路径；种子、warm-up 和其他平台实现不变。四个定长 TA-Lib 金标通过，40 轮配对 0 API/parity 错误；各长度比基线快 6.1%–9.2%，每档至少 38/40 轮更快。T3 在 1K 与 1M 仍慢于 TA-Lib，故此项是有效优化但不关闭该 API 的严格门。见[T3 实测报告](reports/talib-t3-fma-tail-paired-40-2026-12-03.md)和[逐轮数据](../.codex-dist-perf/linux-t3-fma-paired40/results/summary.json)。

## 2026-12-03 T3 FMA 输出多项式试验（拒绝）

将 FMA 尾部的四项 T3 输出多项式改为嵌套 `mul_add`。定向和全 TA-Lib 金标通过，但 40 轮配对在四种长度都比已验收的递推 FMA 基线慢 5.6%–7.5%，且四档都慢于 TA-Lib；候选胜出只有 2–6/40 轮。该改动已撤回，只保留递推 FMA 路径。见[拒绝报告](reports/talib-t3-fma-output-polynomial-rejected-paired-40-2026-12-03.md)与[逐轮数据](../.codex-dist-perf/linux-t3-fma-polynomial-paired40/results/summary.json)。

## 2026-12-03 HMA FMA 加权和试验（拒绝）

为有限值 HMA 的三个滚动加权和增加运行时检测的 FMA 路径。定向 release 测试与 TA-Lib 全指标金标通过，40 轮配对无 API/parity 错误；但 1K/10K 中位延迟分别回退 0.73%/0.60%，100K/1M 只改善 0.32%/0.27%，逐轮胜率为 15/40、16/40、22/40、20/40，且四档仍慢于 TA-Lib。候选代码已撤回。见[拒绝报告](reports/talib-hma-fma-rejected-paired-40-2026-12-03.md)及[逐轮汇总](../.codex-dist-perf/linux-hma-fma-paired40/results/summary.json)。

## 2026-12-03 恢复候选全量 20 轮门禁

HMA 试验撤回后，使用已验收 wheel 对照 TA-Lib 重跑完整门禁：公开指标 603 个 API/规模观测有 129 项慢（1K/100K/1M：51/28/50），覆盖 70 个 API；公式/核心 160 项有 23 项慢（7 个公式、16 个指标，覆盖 10 个 API）。两组均 0 API 错误、0 parity 失败；严格速度门尚未通过，故不能发布。详见[完整门禁报告](reports/talib-full-restored-current-20round-2026-12-03.md)和[原始数据](../.codex-dist-perf/linux-restored-current-multiround-20-2026-12-03/)。

## 2026-12-03 RVI 短序列阈值试验（拒绝）

将增量方差 RVI 路径的最短输入从 4,096 行下调至 256 行。1K/4K 滚动参考测试和 TA-Lib 全指标金标通过，40 轮配对 0 API/parity 错误；但 1K/10K/1M 中位延迟分别回退 0.82%/0.16%/0.18%，100K 仅快 0.05%，逐轮胜率最高 20/40。阈值恢复为 4,096；扩展的 1K 参考回归保留。见[拒绝报告](reports/talib-rvi-threshold-256-rejected-paired-40-2026-12-03.md)和[逐轮数据](../.codex-dist-perf/linux-rvi-threshold-paired40/results/summary.json)。

## 2026-12-03 RVI 长递推 FMA（接纳）

有限输入的 RVI 长序列路径在 x86_64 FMA CPU 上对两条递推更新使用专用硬件 FMA，短序列/非有限输入/其他 CPU 保持既有路径。40 轮 Linux wheel 配对在 10K/100K/1M 中位延迟分别降低 18.71%/18.86%/18.16%，每档 39–40/40 轮更快；1K 慢 0.54%（逐轮归一化统计慢 0.23%）、18/40 胜出。0 API 错误、0 parity 失败，RVI 滚动参考测试和 TA-Lib 全指标金标通过。四种规模仍慢于 TA-Lib，不能关闭严格发布门。详见[RVI FMA 配对报告](reports/talib-rvi-fma-paired-40-2026-12-03.md)与[逐轮数据](../.codex-dist-perf/linux-rvi-fma-paired40/results/summary.json)。

## 2026-12-03 MARKETFI 零量快路径（保留）

AVX2 路径在零成交量掩码全零时跳过安全分母和结果混合；含零值时保持原语义。Release 定向测试与 TA-Lib 全指标 goldens 通过，安装 wheel 40 轮 0 API/parity 错误；四档中位数均未回退，1K 快 5.51%，10K/100K/1M 分别快 0.53%/2.26%/1.63%。长档配对收益证据有限，但单 API 严格 20 轮门在 1K/100K/1M 均通过（0 慢项、0 错误、0 parity 失败；速度比 2.20×/2.21×/1.07×）；完整发布门仍须最终 wheel 逐项复核。见[配对报告](reports/talib-marketfi-zero-mask-fast-path-paired-40-2026-12-03.md)与[逐轮数据](../.codex-dist-perf/linux-marketfi-zero-paired40/results/summary.json)。

## 2026-12-03 ROCR100 AVX2 向量除法（拒绝）

安装 wheel 40 轮配对 0 API/parity 错误；1K 慢 3.55%（8/40 胜出），10K/100K/1M 仅快 0.97%/0.24%/0.43%，胜率 20–25/40。数值回归通过，但短输入回退、长输入收益不足，已恢复原实现。详见[拒绝报告](reports/talib-rocr100-avx2-rejected-paired-40-2026-12-03.md)与[逐轮数据](../.codex-dist-perf/linux-rocr100-avx2-paired40/results/summary.json)。

## 2026-12-04 严格门禁与性能优化进展

当前源码基线 Linux wheel 完成 201 个重叠 API × 3 个长度 × 20 轮（603 项）：0 API 错误、0 数值/NaN 掩码差异，几何平均 speedup 1.5102×；但仍有 122 项慢于 TA-Lib（1K/100K/1M 分别 53/29/40），覆盖 62 个 API。此全量结果早于本节后续局部候选，最终发布轮仍须以全量门禁复测。

- **CDLEVENINGSTAR 实体环形缓存（接纳）**：40 轮配对在 1K/100K/1M 均优于匹配的 Finkit 基线，1M 降低 21.88%，但 1M 仍只有 0.931× TA-Lib。见[报告](reports/cdleveningstar-body-ring-paired-40-2026-12-04.md)。
- **CDLMORNINGSTAR 大输入环形缓存（接纳）**：仅 1,000,000 行及以上走 16 槽实体环；40 轮配对 1M 中位延迟降 2.10%，31/40 轮更快，速度比仍为 0.785×。短/中输入保留原实现。见[报告](reports/morningstar-large-ring-threshold-2026-12-04.md)。
- **HA AVX2 合并输入掩码（拒绝）**：40 轮 Windows x64 配对无 parity/API 错误；1K 只改善 0.97%，100K/1M 分别回退 2.75%/1.50%，已恢复原内核。Windows TA-Lib 0.8.1 对照仅作本机诊断，不能替代 Linux 发布门禁。见[拒绝报告](reports/ha-avx2-bitmask-rejected-2026-12-04.md)及[逐轮结果](reports/ha-avx2-bitmask-paired-40-2026-12-04/summary.json)。
- **RMA 短输入跳过 FMA 候选（拒绝）**：Linux WSL 上以当前公开 `RMA` wheel API 做 40 轮交替配对、0 API/parity 错误。1K 候选慢 70.89% 且 0/40 轮胜出；100K 慢 0.55%；1M 快 0.81%，但只有 23/40 轮胜出。针对性 Release Rust 测试编译因冷 LTO 目标耗时过长而中止，未计为通过；候选已恢复。见[RMA 拒绝报告](reports/rma-short-scalar-linux-rejected-2026-12-04.md)。
- **HA AVX2 开盘向量复用候选（拒绝）**：公开 HA API 40 轮交替配对、0 API/parity 错误；1K/100K/1M 分别慢 0.53%/0.84%/0.22%，更快轮数仅 13/40、17/40、22/40。1M 仍为 TA-Lib 的 0.580×，候选已撤回。见[HA 拒绝报告](reports/ha-ho-register-linux-rejected-2026-12-04.md)和[逐轮数据](reports/ha-ho-register-linux-wsl-paired-40-2026-12-04/summary.json)。
- **ERI AVX2 四行分块（接纳，整库门仍未过）**：长度至少 4,096 行且 CPU 支持 AVX2/FMA 时，批量检查 close 并向量化 high/low 输入及两列输出，EMA 的逐行 FMA 顺序不变。Linux WSL 公开 API 40 轮无 API/parity 错误；1K/100K/1M 配对中位收益为 0.97%/0.05%/3.22%，对应 27/40、20/40、32/40 轮胜出；四行块内无穷值错误索引 4097 的回归通过。1M 仍只有 0.626× TA-Lib speedup，尚未过单项严格门。见[ERI AVX2 报告](reports/eri-avx2-block-linux-2026-12-04.md)及逐轮数据。
- **ERI 候选全量单轮 WSL 诊断（非发布门）**：基线与候选各覆盖 201 个 API × 3 个长度，共 603 项，均 0 API/parity 错误；候选仍有 123 项慢于 TA-Lib，几何平均 1.4998×，最慢包括 HA@1M 0.56×、MACDFIX@1M 0.67×、SUPERTREND@1K 0.70×、ERI@1M 0.72×、SMI@1M 0.75×。仅运行一轮，Fedora WSL/Python 3.14 结果不能替代固定 Linux 20 轮门禁；当前候选不得发布。详见[全量诊断](reports/talib-public-wsl-single-pair-diagnostic-2026-12-04.md)和[机器数据](reports/talib-current-wsl-public-single-pair-2026-12-04/candidate/r1.json)。
- **SMI 幂次容量掩码队列（接纳，整库门仍未过）**：仅在 FMA、`len ≥ 4096` 且 `p ≤ 64` 时启用，避免每行环形回绕判断；40 轮公开 API 配对 0 API/parity 错误，100K/1M 分别快 13.26%/13.11%，胜出 33/40 与 37/40 轮，1K 未显著变化；含 NaN 窗口的输出与基线逐位相同。SMI@1M 仍仅 0.735× TA-Lib。见[SMI 报告](reports/smi-mask-ring-linux-2026-12-04.md)与逐轮数据。
- **被拒绝/作废候选**：CDLEVENINGSTAR 输出预清零移除在 1K/100K 回退约 1.2%/2.1%，条件重排在三档回退约 19%–23%，两项已撤回。RMA 单遍有限值检查的实验代码也已撤回，但其公开 `RMA` 基准没有调用被修改的 `math::moving_avg::rma` helper，原计时不构成有效的接受或拒绝证据。分别见[晚星输出缓冲报告](reports/eveningstar-output-uninit-rejected-2026-12-04.md)、[条件顺序报告](reports/eveningstar-condition-order-rejected-2026-12-04.md)、[RMA 基准作废说明](reports/rma-single-pass-rejected-2026-12-04.md)。
- **无效候选隔离**：一次 3 Inside 环形缓存实验因重复输出数组声明导致释放后裸指针写入，所有候选计时与 parity 结果均作废；环形路径已完全撤回，现有 3 Inside 实现的定向回归通过。详见[作废记录](reports/cdl3inside-ring-trial-invalidated-2026-12-04.md)。相关 wheel 不得作为发布候选或性能证据。

发布结论不变：性能全量门和论文/数据源验收未完成，v0.7.0 仍未打 tag、未创建 GitHub Release，未发布到 crates.io 或 PyPI；WorldQuant 101 公式内容继续排除在源码及发行物之外。

## 2026-12-04 GitHub 安装 wheel 发布门禁复核

从 GitHub 工作流日志复核 PR #46、提交 `0ab0abdc5eaad0da5774ceb72a6d7dd0c2162236` 的 `installed-wheel-gate` 失败原因：API 与数值对照均通过，但逐案例严格性能门未通过。该次 Linux 安装 wheel 结果中，TA-Lib 公共重叠集有 145/603 个中位案例较慢，几何平均 speedup 为 1.5141×；公式/核心集有 23 个慢案例，几何平均为 1.3306×；两组均 0 API 错误、0 parity 失败。日志要求每个案例中位性能都达到参考实现，因此整体几何平均大于 1 不能替代逐项通过。该 CI 快照早于本地 ERI/SMI 新候选，不代表当前工作树结果。

ERI 与 SMI 当前候选各自的 40 轮配对结果均为 0 API/parity 错误；当前 WSL 全量单轮诊断仍有 126/603 项慢、几何平均 1.4961×，只作分诊，不能作发布门。发布前仍需在最终源代码和发行 wheel 上重跑 Linux 全套严格门禁、公式/核心门及跨平台检查。失败工作流：[GitHub installed-wheel-gate](https://github.com/coeasy/finkit/actions/runs/46930528023/job/143637571355)。


## 2026-12-04 当前 ERI/SMI 候选全量 20 轮复核

当前安装 wheel（ERI AVX2 与 SMI 掩码环队列候选，SHA-256 `81b02f74f4e1d21cdd950da10be94029f956b521e2674313215cfb49b5996fab`）在 Fedora 44 / WSL2 / Linux x86_64 上完成完整 20 轮严格门禁。公开 TA-Lib 同名 API 覆盖 603 个案例、12,060 次观测，有 124 项中位数慢于 TA-Lib（1K/100K/1M：51/29/44），几何平均 1.5028×；核心/代表公式覆盖 160 项、3,200 次观测，有 29 项慢，几何平均 1.3151×。两组均为 0 API 错误、0 parity 失败。最慢公开项为 HA@1M 0.59×、ERI@1M 0.69×、SUPERTREND@1K 0.70×；核心重项为 KAMA20、ATR14 和 SAR。严格逐案例发布门仍失败；该 WSL/Python 3.14 结果是候选完整分诊，不替代最终 Linux CI 安装 wheel 发布门。详见[当前候选 20 轮报告](reports/talib-current-smi-20round-linux-wsl-2026-12-04.md)、[机器汇总](reports/talib-current-smi-20round-linux-wsl-2026-12-04/summary.json)和逐轮结果目录。

## 2026-12-04 CVI 短输入优化

将常用 `CVI(10, 10)` 的 AVX2 分派下限从 16,384 行降为 512 行。基准与候选 wheel 都从含此前 ERI、SMI、SuperTrend 等修改的同一工作树构建，只有 CVI 阈值不同。Linux 40 轮配对中，CVI@1K 中位延迟从 2.895 μs 降至 1.725 μs（约快 40%，40/40 轮更快）；100K 变化不到 0.1%，1M 中位数约慢 0.43%且胜负轮数接近一半，均属噪声范围。三档均快于 TA-Lib，0 API 错误、0 parity 失败。当前工作树阈值边界的六档测试均 20/20 轮更快。局部结果不能代替全量发布门，发布前仍须完整复测。详见[CVI 当前候选测量报告](reports/talib-cvi-current-candidate-threshold-512-linux-2026-12-04.md)、[40 轮数据](reports/talib-cvi-current-candidate-threshold-512-40-2026-12-04/summary.json)和[边界数据](reports/talib-cvi-current-candidate-threshold-boundary-20-2026-12-04/summary.json)。

## 2026-12-04 CVI 阈值更新后的完整 Linux 门禁

在包含当前 ERI、SMI、SuperTrend 和 CVI 阈值改动的安装 wheel 上重跑 20 轮严格门：核心/代表公式 27/160 个慢项（1K/10K/100K/1M：10/5/6/6，几何平均 1.314865×）；公开 TA-Lib 同名接口 125/603 个慢项（1K/100K/1M：51/30/44，几何平均 1.500838×）。两组均 0 API 错误、0 parity 失败。CVI 三档均快于 TA-Lib；整库严格门仍失败，故不发布。详见[本轮门禁报告](reports/talib-cvi-threshold-current-full-gate-20-linux-wsl-2026-12-04.md)与原始逐轮目录。新的优先慢项为 HA@1M、ERI@1M、SUPERTREND@1K/100K/1M、MACDFIX@1M、KC@1K、RVI@1K、WCLPRICE@1K；核心层重点处理 KAMA20、ATR14、SAR。最终 release 仍要求固定 Linux CI 安装 wheel 的完整门禁通过。

### 2026-12-04 HA 标量路径对照

为诊断 HA@1M，比较关闭 1K/100K/1M 三档 AVX2 分块的标量候选与当前 AVX2 路径，Linux 安装 wheel 40 轮交替配对，0 API 错误、0 数值/NaN 掩码差异。标量在 1K/100K/1M 分别慢 41.29%/9.26%/8.92%，仅 0/40、5/40、6/40 轮胜出，因此拒绝候选并恢复 1,000 行 AVX2 启用阈值。HA@1M 仍是严格门慢项，不能仅凭路径切换解决。详见[HA 标量候选报告](reports/talib-ha-scalar-only-rejected-paired-40-2026-12-04.md)及[逐轮数据](reports/talib-ha-scalar-only-paired-40-2026-12-04/summary.json)。

另测了正数/有限值合并 SIMD 掩码：40 轮下 100K 中位数仅快 0.35%（24/40 轮胜），1K 与 1M 分别慢 2.17% 与 0.46%，无 parity/API 失败。收益未超过噪声且长档未改善，已撤回；见[正值掩码候选报告](reports/talib-ha-positive-mask-rejected-paired-40-2026-12-04.md)和[逐轮数据](reports/talib-ha-positive-mask-paired-40-2026-12-04/summary.json)。

### 2026-12-04 SuperTrend AVX2 收盘价读写对照

将 AVX2 分块里的当前/前一日收盘价由临时向量数组改成递推时从输入切片直接读取。40 轮三档配对均为 0 API/parity 失败；候选中位数较低 0.80%–1.77%，但 1M 仅 24/40 轮更快，且仍只有 TA-Lib 的 0.706×/0.796×/0.764×，故撤回此改动。见[SuperTrend 收盘价读取候选报告](reports/talib-supertrend-close-direct-rejected-paired-40-2026-12-04.md)和[逐轮数据](reports/talib-supertrend-close-direct-paired-40-2026-12-04/summary.json)。

### 2026-12-04 KAMA20 branchless ER 对照

将 ER 的零波动/上界分支改写为 `abs(change) / max(volatility, abs(change))` 并保留 1.0 上限，分别比较 KAMA20 公式与指标路径的四档 40 轮安装 wheel。8 个案例均为 0 API/parity 失败，但全部回退 2.10%–4.35%，每项候选胜出仅 1–11/40 轮，故撤回；KAMA20 仍是核心慢项。详见[KAMA ER 候选报告](reports/talib-kama-branchless-er-rejected-paired-40-2026-12-04.md)和[逐轮数据](reports/talib-kama-branchless-er-paired-40-2026-12-04/summary.json)。

### 2026-12-04 HA 开盘列直写候选（未完成性能测量）

尝试让 AVX2 HA 内核将递推得到的开盘值直接写入最终输出缓冲，并从该缓冲读取向量以计算高低价，避免四值临时数组。Linux release 定向回归 `test_heikin_ashi_avx2_partial_chunk_fallback_matches_scalar` 在候选上通过（1/1）；WSL 根文件系统异常后，改用 Windows 11 / Ryzen 7 8700G、TA-Lib 0.8.1 的安装 wheel 进行 40 轮交替配对。候选在 1K/100K/1M 分别慢 28.7%/11.9%/13.8%，胜出仅 1/40、8/40、4/40 轮，0 API 错误、0 parity 失败，故撤回直写优化并保留回退覆盖测试。Windows 结果只用于筛除候选，不替代最终 Linux 门禁。详见[HA 直写候选报告](reports/talib-ha-open-direct-windows-rejected-paired-40-2026-12-04.md)与[逐轮数据](reports/talib-ha-open-direct-windows-paired-40-2026-12-04/summary.json)。

### 2026-12-04 CDLTASUKIGAP 百万行 AVX2 分块扩展

移除 Tasuki Gap AVX2 分块原有的 500,000 行上限，保留 65,536 行启动阈值、非有限值回退和其余计算逻辑。Windows 安装 wheel 上使用 TA-Lib Python/C 0.8.1 对百万行输入进行 40 轮交替配对：候选中位延迟 1,492.55 μs，基线 2,069.05 μs，降低 30.14%；候选 39/40 轮更快，较 TA-Lib 为 1.505×，API 错误与 parity 失败均为 0。该候选保留；最终仍需在 Linux 安装 wheel 完整门禁中复核。详见[定向配对报告](reports/talib-cdltasukigap-avx2-1m-windows-paired-40-2026-12-04.md)和[原始数据](reports/talib-cdltasukigap-avx2-1m-windows-paired-40-2026-12-04/summary.json)。

### 2026-12-04 ERI 标量 FMA 候选

将 ERI 的 AVX2 四行分块启动门槛提高到 2,000,000 行，以测试 100K/1M 标量 FMA 的表现。Windows 安装 wheel 40 轮交替配对中，100K 配对收益为 -3.15%（12/40 胜），1M 为 -11.20%（10/40 胜），0 API 错误、0 parity 失败。候选退化，恢复 4,096 行 AVX2 门槛。ERI@1M 仍是 Linux 严格门慢项。详见[候选拒绝报告](reports/talib-eri-scalar-windows-rejected-paired-40-2026-12-04.md)和[原始数据](reports/talib-eri-scalar-windows-paired-40-2026-12-04/summary.json)。

### 2026-12-04 HMA 兼容绑定替代实现候选

将 Python 兼容绑定临时从 `moving_avg::hma` 切换到现有 `indicators::hma`，默认周期 20。Windows 安装 wheel 的 40 轮配对在 1K/100K/1M 分别退化 32.04%/30.87%/31.69%，每档胜出 0/40，0 API/parity 失败。已撤回路由改动，恢复原调用。HMA 仍需针对其当前计算内核继续优化并以 Linux 安装 wheel 复核。详见[候选拒绝报告](reports/talib-hma-indicator-route-rejected-windows-paired-40-2026-12-04.md)和[原始数据](reports/talib-hma-indicator-route-windows-paired-40-2026-12-04/summary.json)。

另将默认周期 20 的 `moving_avg::hma` 切换为三段 WMA 物化路径进行 40 轮配对。相对融合路径，1K/100K/1M 延迟收益为 -54.03%/-251.53%/-115.81%，胜出 1/40、0/40、0/40，API/parity 错误均为 0；候选已删除。详见[物化路径拒绝报告](reports/talib-hma-materialized-rejected-windows-paired-40-2026-12-04.md)和[原始数据](reports/talib-hma-materialized-windows-paired-40-2026-12-04/summary.json)。

### 2026-12-04 CDL3OUTSIDE 分支少写候选

将嵌套短路条件改为无短路布尔比较并每行合并写一次输出。Windows 安装 wheel 40 轮配对在 1K/100K/1M 分别慢 19.90%/32.47%/25.23%，胜出 1/40、0/40、0/40，API/parity 失败均为 0。候选已撤回。详见[候选拒绝报告](reports/talib-cdl3outside-branchless-rejected-windows-paired-40-2026-12-04.md)与[逐轮结果](reports/talib-cdl3outside-branchless-windows-paired-40-2026-12-04/summary.json)。

### 2026-12-04 KC EMA/ATR 种子循环融合候选

将 EMA 种子、EMA 递推与 ATR 种子遍历合并为一趟。Windows 安装 wheel 40 轮配对在 1K/100K/1M 分别回退 1.80%、改善 2.49%/3.96%，更快轮数为 13/40、23/40、23/40；API 错误与 TA-Lib 数值/NaN 掩码差异均为 0。收益幅度和稳定性不足，且 1K 回退，已恢复原循环。Windows 结果只作候选筛选；KC@1K 仍须按 Linux 发布门优化并复测。详见[拒绝报告](reports/talib-kc-seed-loop-fusion-rejected-windows-paired-40-2026-12-04.md)及[逐轮数据](reports/talib-kc-seed-fusion-windows-paired-40-2026-12-04/summary.json)。

### 2026-12-04 当前源码完整回归

从当前工作树重建 Windows abi3 release wheel 后，在隔离安装目录运行完整 Python binding 套件（207 passed、4 skipped）和 `cargo test -p qx-finkit`（通过：3,183 个单元测试、crate 集成测试以及 243 个 doctest；6 个 doctest 忽略）；`cargo fmt --all -- --check` 和 `git diff --check` 通过。因子目录、模型、数据适配器定向测试 64 项通过，包含 GTJA Alpha191 独立 NumPy 金标对照；打包后的库清单不含 WorldQuant 101 公式库。完整记录与 wheel SHA-256 见[当前源码 Windows 验证报告](reports/v0.7.0-current-source-windows-validation-2026-12-04.md)。该报告不替代 Linux TA-Lib 严格性能门：最新可用 Linux 快照仍有公开 API 125/603、核心/公式 27/160 项慢于 TA-Lib；v0.7.0 尚未发布。
### 2026-12-04 CVI 短输入优化独立复测

将常用 `CVI(10, 10)` 的 AVX2 分派下限从 16,384 行降为 512 行。同一提交、同一 release 配置的基准 wheel 与候选 wheel 交替对比 40 轮，CVI@1K 中位延迟从 2.832 μs 降至 1.712 μs（约快 39.5%，40/40 轮更快）；100K 与 1M 分别变化约 -0.02% 与 +0.15%，属于噪声范围。CVI@1K/100K/1M 候选相对 TA-Lib 分别为 1.176×/1.395×/1.160×。另在 512、513、1,024、4,096、8,192、16,383 行做 20 轮阈值边界测量，六档均 20/20 轮更快。两组均为 0 API 错误、0 parity 失败。此优化只覆盖 CVI 与该 Linux AVX2 环境，必须继续运行全量严格门禁后才能评估发布。详见[测量报告](reports/talib-cvi-avx2-threshold-512-linux-2026-12-04.md)、[40 轮机器数据](reports/talib-cvi-avx2-threshold-512-exact-linux-2026-12-04/summary.json)和[边界数据](reports/talib-cvi-avx2-threshold-boundary-linux-2026-12-04/summary.json)。

## 2026-12-04 Linux 安装 wheel 20 轮门禁（提交 `1498220`）

GitHub Actions 的 Linux x86_64 严格门覆盖 201 个公开重叠 API × 3 种输入长度（603 项）以及核心/代表公式组 160 项（4 种输入长度），每项交替测量 20 轮。公开组有 **193/603** 项中位数慢于 TA-Lib，几何平均 1.398236×；核心组有 **63/160** 项慢，几何平均 1.1902×。两组均为 0 API 错误、0 数值差异、0 NaN 掩码差异。几何平均快于 1×不能抵消逐项失败，v0.7.0 仍不得发布。完整逐项表和机器摘要见[门禁报告](reports/talib-pr-head-1498220-linux-gate-20-2026-12-04/README.md)。

公开组最慢项为 PERCENTRANK@1M 0.604×、PERCENTRANK@100K 0.610×、RVI@1K 0.611×；三档均慢的家族还包括 SuperTrend、RMA、HA、WAD、CMF、TRIMA、HMA、TEMA/T3、OBV、VAR、TSI、多项蜡烛形态等。核心层全尺寸慢项包括 ATR14 公式与指标、OBV、TEMA20、STD20、KAMA20、STDDEV20、MACD 与 CORREL30。按共享滚动/递推内核优先，再逐指标热路径和蜡烛形态逐个处理；每项保留 parity 与 NaN 掩码检查，只有合并候选重跑全部 763 项后慢项归零才可发布。报告对应固定提交与 Linux runner，不能用 Windows/WSL 结果替代。

### PERCENTRANK 有序窗口候选（拒绝）

将 `timeperiod=100` 的 AVX2 逐窗比较切换为有序滚动窗口。Windows 安装 wheel 40 轮同源配对在 1K/100K/1M 分别慢 30.96%/31.04%/25.20%，各档更快轮数为 0/40、1/40、2/40；0 API/parity 错误。候选已撤回，保留 AVX2 直接计数路径。详见[拒绝报告](reports/talib-percentrank-sorted-window-rejected-windows-paired-40-2026-12-04.md)和[逐轮数据](reports/talib-percentrank-sorted-window-rejected-windows-paired-40-2026-12-04.json)。

## 2026-12-04 PERCENTRANK 批量 AVX2 候选与最新严格门禁（提交 `9eef39fb`）

在有限输入的 AVX2 路径中一次处理相邻四个输出窗口，共享加载重叠输入块，再扣除各窗口边界元素。相对前一版 Finkit wheel 的 Windows 40 轮配对在 1K/100K/1M 中位延迟下降 7.47%/8.60%/14.20%，候选胜出 35/40、35/40、39/40 轮，0 API 错误、0 parity 失败；因此保留此实现。该机上候选对 TA-Lib 的 2.589×–2.723×速度比不代表 Linux 发布环境。

同一提交在 Linux 安装 wheel 通过所有 API、数值、架构快路径和平台构建检查；严格全量 20 轮门禁仍失败：公开同名接口慢 **118/603**（1K/100K/1M 为 52/28/38，几何平均 1.554382×），核心/公式慢 **22/160**（1K/10K/100K/1M 为 11/3/4/4，几何平均 1.342979×）。两组 0 API 错误、0 数值差异、0 NaN 掩码差异。PERCENTRANK 在 Linux 分别为 TA-Lib 的 0.969×/0.979×/0.978×，已大幅改善但尚未快过 TA-Lib。公开最慢项为 HA@1M 0.456×、SUPERTREND@1K 0.649×、MACDFIX@1M 0.688×、ERI@1M 0.696×、KC@1K 0.721×、VORTEX@1M 0.722×和 SMI@1M 0.754×；公式层优先项是 ATR14、KAMA20、SAR 与 TEMA20。**尚有 140 个严格案例未达标，禁止发布 v0.7.0。**完整报告见[最新门禁结果](reports/talib-pr-head-9eef39fb-linux-gate-20-2026-12-04/README.md)、[公开逐项数据](reports/talib-pr-head-9eef39fb-linux-gate-20-2026-12-04/all-current-public-overlap/summary.md)、[核心逐项数据](reports/talib-pr-head-9eef39fb-linux-gate-20-2026-12-04/release-formula-core/summary.md)和[PERCENTRANK 配对记录](reports/talib-pr-head-9eef39fb-linux-gate-20-2026-12-04/talib-percentrank-avx2-batch-windows-paired-40-2026-12-04.md)。

## 2026-12-04 发布优先级调整

维护者最新决定为先发布 v0.7.0，再继续收敛 TA-Lib 性能差距。自此，本版本的发布阻断条件为同一提交上的核心正确性测试、文档检查、Python wheel、跨语言构建、依赖与版本契约全部通过；TA-Lib 逐项速度门继续运行并完整记录，但作为非阻断性能追踪项。发布说明必须披露最新 Linux 对照慢项数量，不得声称所有因子均快于 TA-Lib。后续优化仍按本计划逐项实测并保留数值/NaN 一致性，目标不变。

本轮 `d4650785` 的核心 CI 发现 ATR 公式快路径在遇到非有限值时未回退通用执行器，造成公式结果语义差异（3,185 通过、1 失败）。已在 `b48c1ec8` 改为融合检测后回退，有限值路径保留单遍优化；该提交的完整 CI 与 wheel 门禁仍待结果。当前 Windows 配对不替代 Linux 正式数据；WQ101 公式集继续因授权未确认而排除，GTJA Alpha191 继续标注实验性。
