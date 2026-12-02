# Benchmark Results · 性能基准

> 本页是性能证据入口，不把历史单机数字包装成永久产品承诺。完整方法见 [BENCHMARK_VS_TALIB.md](./BENCHMARK_VS_TALIB.md)，竞争策略见 [competitive-positioning-zh.md](./competitive-positioning-zh.md)。

## 2026-12-02 旧候选全量公开接口 20 轮门禁（历史二进制）

旧候选扩展 SHA-256 为 `96EFFA5F…320C30`，与当前源码 wheel 的扩展二进制不同。该历史报告记录旧候选的 TA-Lib 配对测量，不能作为当前 wheel 发布证据，也不能与新 wheel 的单轮或 20 轮结果混用。历史逐项数据见[旧候选报告](reports/talib-current-matched-public-paired-20-2026-12-02.md)。

## 2026-12-02 v0.7.0 最终 wheel 门禁（性能门通过）

最终 v0.7.0 wheel 在 Windows x64、Python 3.13.13、TA-Lib Python/C 0.8.1 上完成 201 个公开同名 API × 1K/100K/1M、20 轮共 603 项对照。wheel SHA-256 为 `BA1D56117DA283E1D5B6015BDB2C06E64B54778286E8FD48A658A639980C180F`，Rust 扩展 SHA-256 为 `E5DBAC50536655B74DD66286C71A3AB2EB88340FCBC23EE643E4E7E9AB1548DB`。0 API 错误、0 parity 失败、0 慢项，几何平均 2.0479×，严格逐项性能门通过。详情见[最终 wheel 门禁报告](reports/talib-v0.7.0-final-wheel-public-20-2026-12-02.md)及[603 项机器数据](reports/talib-v0.7.0-final-wheel-public-20-2026-12-02.json)。

同一最终 wheel 的核心指标/公式门禁覆盖 128 个指标与 32 条代表公式 × 1K/10K/100K/1M，20 轮共 160 项中位数、3,200 个观测，0 API/parity 错误、0 慢项，几何平均 2.0951×。完整 Python 绑定套件为 204 项通过；核心门禁见[报告](reports/talib-v0.7.0-final-wheel-core-20-2026-12-02.md)及[机器摘要](reports/talib-v0.7.0-final-wheel-core-20-2026-12-02.json)。

r28 为最终 wheel 前的历史候选：几何平均为 2.0654×。v0.7.0 最终 wheel 已在同类门禁下复测。r27 为更早历史候选，详情见[r27 历史报告](reports/talib-r27-public-gate-20-2026-12-02.md)及[603 项机器数据](reports/talib-r27-public-gate-20-2026-12-02.json)。

该门禁范围内每条核心指标与代表公式均快于 TA-Lib。这 32 条代表表达式不等于对整个公式语言所有组合或 GTJA191 每条因子的 TA-Lib 对照；GTJA 复合因子没有同构 TA-Lib 基准，性能需使用固定面板和自有基线。WorldQuant 101 公式集不属于当前源码或发行范围。

本轮修改将 97 个 NumPy 直通兼容 API 暴露为原生函数别名，移除成功调用的 Python 包装层；完整 Python 绑定套件 204 项通过。r24/r28 报告保留为历史候选证据：

- 历史基线：[r24 20 轮报告](reports/talib-r24-public-gate-20-2026-12-02.md)及[机器数据](reports/talib-r24-public-gate-20-2026-12-02.json)。

此结果取代下面 r8 的历史门禁结论。r8 使用旧候选与不同计时探测，不能代表 v0.7.0 最终 wheel，也不作为当前发布性能证据。此前开发候选中的 WQ101 与 GTJA Alpha191 共 292 条公式曾通过独立 NumPy 参考值对照；WQ101 公式集现已从当前候选移除，GTJA 数据集版本/字段口径仍需逐源验收。GTJA 权利状态见随包声明；声明不代表获得授权。

- 历史对照：[r8 wheel 全量公开接口 20 轮报告](reports/talib-fresh-wheel-r8-public-paired-20-2026-12-02.md)（603 行机器数据：`reports/talib-fresh-wheel-r8-public-paired-20-2026-12-02.json`）、[r8 核心/公式 20 轮报告](reports/talib-fresh-wheel-r8-release-core-paired-20-2026-12-02.md)、[LINEARREG_SLOPE 优化复核](reports/talib-fresh-wheel-r8-linearreg-slope-paired-20-2026-12-02.md)。
- 更早对照：[r7 wheel 全量公开接口单轮定位](reports/talib-fresh-wheel-r7-public-single-2026-12-02.md)、[热点 20 轮复核](reports/talib-fresh-wheel-r7-hotspots-paired-20-2026-12-02.md)、[蜡烛形态复核](reports/talib-fresh-wheel-r7-candlestick-focus-paired-20-2026-12-02.md).
- 历史失败基线：[2026-11-30 TA-Lib 慢案例逐项明细](reports/talib-release-gate-slow-cases-2026-11-30.md)，用于追溯本轮优化前的热点，不代表当前 wheel 性能。

## 当前性能合同

本地对比两个已安装候选版本时，使用 `scripts/benchmark_talib_paired_candidates.py`；脚本按 API、数据规模和轮次交替测量，输出配对机器数据，适合筛选优化候选，不替代最终 wheel 发布门禁。

Finkit 将性能验证拆成四层：

1. **正确性先行**：TA-Lib parity、batch/streaming convergence、full/range equivalence；
2. **算法退化门禁**：O(n) 热路径、zero-allocation `_into`、HT_SINE release throughput；
3. **同机竞品配对**：Finkit vs TA-Lib C / Rust `ta`；
4. **产品工作负载**：Formula compile-once/eval-many、FactorPlan、DirtyRange、multi-language end-to-end。

CI 中 `Memory and performance regression` 使用 `--release --test-threads=1` 执行性能合同，避免把普通 debug unit-test 并发和共享 runner 抖动误判成实现退化。

## 当前阻断门禁

### Zero-allocation hot path

`core/tests/memory_regression.rs` 锁定 caller-owned SMA `_into` 热路径不产生堆分配。

### Relative algorithmic advantage

`core/tests/performance_regression.rs` 将 optimized rolling SMA 与故意的 O(n × period) naive reference 放在同一进程比较，防止线性 rolling kernel 回退成重复窗口求和。

### HT_SINE throughput

历史合同 `< 1000 ns/bar` 保留，但已经从普通 debug unit test 的不稳定墙钟判断迁移到：

```bash
cargo test -p qx-finkit --test performance_regression --release --locked -- --test-threads=1
```

通过 warm-up + 多轮中位数，在正确的 optimized build 中执行绝对吞吐预算。

## TA-Lib C head-to-head

一键运行：

```bash
./scripts/bench-vs-talib.sh --precision
```

脚本现在会记录：

- commit SHA；
- dirty working tree 状态；
- OS / architecture / processor；
- Rust / Cargo；
- Python；
- TA-Lib 版本；
- Criterion paired rows。

输出到 `dist/bench/`：

- `environment.json`；
- `results.json`；
- `summary.md`；
- `finkit-vs-talib.md`；
- 可选 precision JSON/Markdown。

如果没有发现足够的 Finkit / TA-Lib paired rows，报告器支持 `--require-pairs` 直接失败，避免“没有真实数据却生成成功报告”。

## 定期竞争基准

当前安装 wheel 的全量公开 API 20 轮门禁可用 `scripts/benchmark_talib_current_20round_gate.py`。它按 TA-Lib coverage contract 校验 201 个同名 API 与参考版本，在一个进程内逐案例交替测量 20 轮，并对每个长度分别要求中位 speedup 严格大于 1.0×。机器结果包含全部逐项行、慢项、API/parity 错误和 wheel import 路径。

Python installed-wheel 全量对照脚本 `scripts/benchmark_talib_all_current_gate.py --require-each-faster` 要求上游 201 个函数在每个输入规模都有配对行、数值 parity 通过，且每一行 `TA-Lib elapsed / Finkit elapsed > 1.0x`。几何平均只作诊断，不能掩盖慢项。默认输入规模为 1K、100K、1M。单轮 `scripts/benchmark_talib_release_gate.py --require-each-faster` 同样会严格要求核心指标与代表公式的每一行都快于 TA-Lib。

发布工作流用 20 轮案例中位数稳定计时：`release-formula-core` 的公式和基础指标、`all-current-public-overlap` 的全部 201 个公共重叠入口均逐案例作为阻断门禁；每条公式/指标在所有输入长度上的中位速度比必须严格大于 1.0，API 错误和 parity 失败也阻断发布。几何平均只作摘要，不允许抵消任何慢项。该门禁仍只覆盖 8 条代表公式及当前公开 TA-Lib 重叠接口；它不等于验证整个公式语言的所有表达式组合。

公式计划门禁目前含 8 条代表表达式、4 个输入长度，覆盖 MA、EMA、KAMA、RSI、ATR、ROC、STD 和 BOLL。它验证公式计划执行器这些常用重叠路径，不等于验证整个公式语言的每一种函数组合。Alpha158/Alpha360 与 Qlib 输出做列序和数值校验并单独记录吞吐；GTJA Alpha191 和其他因子库按各自锁定来源的金标验算。WorldQuant 101 公式集不在当前源码或发行范围。因子库没有与 TA-Lib 同构的整库 API，因此性能以固定面板规模、整库吞吐和自有版本基线报告；只有存在严格同构实现的单项表达式才纳入 TA-Lib 逐项对照。

`.github/workflows/competitive-benchmark.yml` 每周在固定 GitHub Linux runner 上：

- 安装契约钉住的 TA-Lib C 版本（`tests/contracts/talib_coverage_matrix_v1.json` 的 `talib_core_version`，当前 `0.8.1`），并在记录环境时校验实际安装版本一致；
- 编译并运行真实 `talib_c_comparison` Criterion benchmark；
- 要求至少存在有效配对结果；
- 阻止超过 TA-Lib 25% 的严重退化；
- 上传 environment + report + machine-readable results artifact。

25% 是**严重退化保护线**，不是最终目标。对于高频核心 watchlist，长期目标仍然是 `Finkit <= TA-Lib`，即 `speedup >= 1.0x`。

## 2026-12-01 Python 包装优化后 TA-Lib 20 轮对照

对前一 ATR-SIMD 包装基线和当前候选包交替配对，运行 Windows 11 AMD64、Python 3.13.13、NumPy 2.5.3、TA-Lib Python/C 0.8.1。201 个同名公共 API × 1K/100K/1M × 20 轮共 12,060 个观测；两侧均为 0 API 错误、0 parity 失败。按逐 API / 逐规模 20 轮中位数，基线有 72/603 慢项，当前候选 54/603，候选慢项分布为 50/2/2；逐案例几何均值分别为 1.7945× 和 1.8431×。**两个 package 的 Rust 扩展二进制 SHA-256 不同**，所以这些前后差值不能归因于 Python 包装单项改动；当前候选的 TA-Lib parity 和严格门结果有效，且仍未通过逐项门。匹配同一扩展二进制的包装专项复测正在进行。见[配对报告](reports/talib-signature-wrapper-full-gate-paired-20-2026-12-01.md)和[机器汇总](reports/talib-signature-wrapper-full-gate-paired-20-2026-12-01/summary.json)。

同一原生扩展二进制的核心/公式严格门禁也已完成：32 条公式 + 128 个指标 × 4 个输入长度 × 20 轮，0 API/parity 错误；当前候选 11/160 项慢（按 1K/10K/100K/1M 为 9/1/1/0），几何平均 1.8997×。完整表见[匹配二进制核心/公式报告](reports/talib-signature-wrapper-release-core-paired-20-2026-12-01.md)及[机器结果](reports/talib-signature-wrapper-release-core-matched-paired-20-2026-12-01/summary.json)。

WMA 的无 `out` Python 调用已切换到原生分配并返回结果的入口，去掉 Python 侧分配结果数组后再调用 Rust 写入的往返。相同扩展二进制 20 轮配对中，1K/10K/100K/1M 延迟分别降低 16.2%/2.6%/1.4%/1.9%，4 种规模均快于 TA-Lib 中位数，且 0 API/parity 错误。1K 中位优势只有 0.9%，仍需纳入最终全量复测。详见[WMA 配对报告](reports/talib-wma-output-allocation-paired-20-2026-12-01.md)与[机器结果](reports/talib-wma-output-allocation-paired-20-2026-12-01/summary.json)。

EMA float64 无 `out` 调用也切换到原生结果入口，保留 float32 和 `out=` 路径。相同扩展二进制 20 轮配对中，1K EMA 指标中位耗时降低 15.4%（18/20 轮更快），10K 降低 3.5%；100K/1M 与旧路径差异在测量波动范围内。指标和代表公式在四档长度均快于 TA-Lib，0 API/parity 错误。详情见[EMA 配对报告](reports/talib-ema-output-allocation-paired-20-2026-12-01.md)和[机器结果](reports/talib-ema-output-allocation-paired-20-2026-12-01/summary.json)。

CUMSUM 的包级函数改为直接引用已返回 NumPy 数组的原生函数，避免每次调用再进入旧结果转换器。相同扩展二进制 20 轮对照中，1K 延迟降低 17.2%（19/20 轮更快），1K/100K/1M 中位数分别快于 TA-Lib 1.024×/1.399×/1.167×，0 API/parity 错误。结果见[CUMSUM 配对报告](reports/talib-cumsum-direct-paired-20-2026-12-02.md)及[机器结果](reports/talib-cumsum-direct-paired-20-2026-12-02/summary.json)。

**当前聚合门状态**：上一份完整公开接口 20 轮报告在上述 WMA/CUMSUM Python 包装改动前有 54/603 项慢。两项各自的 20 轮专项确认原慢项现已逐项超过 TA-Lib；因此预计当前慢项为 52/603，但完整 201 API × 3 规模 × 20 轮尚未重跑。EMA 改动对应的指标原本均快于 TA-Lib，专项复测仍通过。当前版本仍有慢项，不能发布；最终发布检查必须重跑完整聚合门并逐项通过。

## 2026-11-28 最新 TA-Lib 对照

当前本地候选 wheel 对 201 个同名 API × 1K/100K/1M 做了五轮完整复测：共 3,015 个观测，0 API/parity 错误，五轮中位几何平均 1.92375×。按案例取五轮中位后，唯一未严格超过 1.0× 的是 OBV@1M（0.99968×）；另做十轮 OBV 聚焦复测后中位为 1.00731×，属于临界波动。WAD 与 CMOU 的 AVX2 热点优化均经五轮数值和性能对照通过。完整证据见[全量五轮汇总](reports/talib-full-multiround-cmou-avx2-2026-11-28/summary.md)及[最终复核报告](reports/talib-final-performance-2026-11-28.md)。单轮 `--require-each-faster` 仍可能因临界计时在不同 API 间失败；发布前还需完成 WQ101/GTJA191/Alpha360 的独立数值金标，因此目前没有发布新版本。

公式单独比较 32 个指标与 8 条代表公式，独立进程五轮后，120 个案例的逐案例中位比值全部达标（Finkit/对照 < 1）；24 个采样公式均快于对应参考，0 API/parity 错误。详细数据见[五轮汇总](reports/talib-formula-gate-repeat-2026-11-28.md)。
## GTJA Alpha191 面板基准

cargo bench -p qx-finkit --bench factor_library_bench 包含固定 250 日 × 16 标的的 GTJA 全库扫描。2026-12-01 Linux x86_64 Rust release Criterion 扫描 191 项，区间 101.35–111.73 ms，估算吞吐 6.84–7.54M 因子输出单元/秒。它没有同构 TA-Lib 因子对照，且仍需独立逐公式数值金标；不能据此宣称整库全面快于 TA-Lib。详细口径见 [GTJA Alpha191](gtja-alpha191.md)。
## 历史快照如何阅读

仓库中的 `BENCHMARK_REPORT.md` 当前保存的是 **2026-06-24 Windows x86_64 AVX2** 快照。该快照记录的六个核心配对结果为：

| 指标 | Finkit | TA-Lib C | 当时 speedup |
| --- | ---: | ---: | ---: |
| SMA(20) | 12.75 µs | 20.19 µs | 1.58x |
| EMA(12) | 20.73 µs | 29.66 µs | 1.43x |
| RSI(14) | 26.60 µs | 55.12 µs | 2.07x |
| MACD(12,26,9) | 97.53 µs | 101.07 µs | 1.04x |
| BBANDS(20,2) | 41.74 µs | 56.53 µs | 1.35x |
| ATR(14) | 39.78 µs | 61.28 µs | 1.54x |

这些值只能表述为“该 commit / 该机器 / 该工具链的测量结果”，不能直接扩展成“Finkit 永远快 1.2–3.2x”。

## Benchmark 复现

```bash
# 专用 regression gates
cargo test -p qx-finkit --test memory_regression --release --locked -- --test-threads=1
cargo test -p qx-finkit --test performance_regression --release --locked -- --test-threads=1

# Rust ecosystem comparison
cargo bench -p qx-finkit --bench competitive_bench --locked

# TA-Lib C paired comparison（需安装 TA-Lib C）
cargo bench -p qx-finkit --bench talib_c_comparison --features talib-c --locked

# 构建全部 benchmark，防止 benchmark 源码腐化
cargo bench -p qx-finkit --no-run --locked
```

## 接下来真正需要优化的性能面

单指标微基准只是一部分。下一阶段必须持续补齐：

- Formula parse+eval vs compile-once+eval-many；
- FactorPlan discovery vs planned execution；
- Factor full vs DirtyRange range vs range-into；
- 100K / 1M rows 下 recomputed rows 比例；
- BufferArena / scratch allocation；
- Python NumPy / Node TypedArray / C ABI 的 end-to-end binding 成本；
- 多指标 compute-many 公共中间结果复用。

Finkit 的性能目标是：**在等价正确性下，让一次计算足够快，让重复计算越来越便宜，让局部数据变化只付局部成本。**

## 2026-12-02 旧候选重新定位（历史二进制）

此处记录的是旧扩展候选（SHA-256 `96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`），与当前源码 wheel 不同。旧候选和 TA-Lib 0.8.1，对 201 个公开重叠 API × 1K/100K/1M 做了单轮定位。603 项中有 52 项本轮慢于 TA-Lib（47/2/3），几何平均 1.8484×；0 API 错误、0 parity 失败。完整慢项与本轮比值见[诊断报告](reports/talib-current-matched-dec02-diagnostic.md)和[机器结果](reports/talib-current-matched-dec02-diagnostic.json)。这是热点定位，不是发布门禁；当前慢项仍未全部通过 20 轮逐项门槛。

当时构建遇到的 Cargo 镜像阻塞已解决；当前源码 wheel 已成功构建。旧候选的单轮与 20 轮数据仅保留为历史性能诊断。

同一候选的核心/公式 20 轮门禁已重跑：32 个指标/公式 × 4 种规模，共 160 项、3,200 次配对观测，0 API 错误、0 parity 失败，几何均值 1.9114×。逐项门禁仍有 10/160 慢项（1K/10K/100K/1M：8/1/1/0），包括公式 MA20/RSI14、指标 AD/BBANDS20/MIDPOINT14/OBV@1K/10K/100K/RSI14/TRANGE。WMA20 当前四种规模均通过，1K 中位 1.0089×。详见[核心/公式 20 轮报告](reports/talib-current-matched-core-paired-20-2026-12-02.md)与[机器结果](reports/talib-current-matched-core-paired-20-2026-12-02/summary.json)。该门禁仍失败，且当前完整公开 API 只有单轮定位、尚无当前源码的 20 轮全量报告，因此不能发布。

原生函数直连的短数组试验仅调整 14 个包装入口，20 轮中位延迟平均下降 3.0%，仍有 11/14 项不快于 TA-Lib；该做法还会绕过包级异常翻译，因此不合入。见[配对试验报告](reports/talib-direct-native-alias-matched-2026-12-02.md)。
