# Benchmark Results · 性能基准

> 本页是性能证据入口，不把历史单机数字包装成永久产品承诺。完整方法见 [BENCHMARK_VS_TALIB.md](./BENCHMARK_VS_TALIB.md)，竞争策略见 [competitive-positioning-zh.md](./competitive-positioning-zh.md)。

## 当前性能合同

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

Python installed-wheel 全量对照脚本 `scripts/benchmark_talib_all_current_gate.py --require-each-faster` 要求上游 201 个函数在每个输入规模都有配对行、数值 parity 通过，且每一行 `TA-Lib elapsed / Finkit elapsed > 1.0x`。几何平均只作诊断，不能掩盖慢项。默认输入规模为 1K、100K、1M。单轮 `scripts/benchmark_talib_release_gate.py --require-each-faster` 同样会严格要求核心指标与代表公式的每一行都快于 TA-Lib。

发布工作流用 20 轮案例中位数稳定计时：`release-formula-core` 的公式和基础指标、`all-current-public-overlap` 的全部 201 个公共重叠入口均逐案例作为阻断门禁；每条公式/指标在所有输入长度上的中位速度比必须严格大于 1.0，API 错误和 parity 失败也阻断发布。几何平均只作摘要，不允许抵消任何慢项。该门禁仍只覆盖 8 条代表公式及当前公开 TA-Lib 重叠接口；它不等于验证整个公式语言的所有表达式组合。

公式计划门禁目前含 8 条代表表达式、4 个输入长度，覆盖 MA、EMA、KAMA、RSI、ATR、ROC、STD 和 BOLL。它验证公式计划执行器这些常用重叠路径，不等于验证整个公式语言的每一种函数组合。Alpha158/Alpha360 与 Qlib 输出做列序和数值校验并单独记录吞吐；WQ101、GTJA Alpha191 和其他因子库按各自锁定来源的金标验算。因子库没有与 TA-Lib 同构的整库 API，因此性能以固定面板规模、整库吞吐和自有版本基线报告；只有存在严格同构实现的单项表达式才纳入 TA-Lib 逐项对照。

`.github/workflows/competitive-benchmark.yml` 每周在固定 GitHub Linux runner 上：

- 安装契约钉住的 TA-Lib C 版本（`tests/contracts/talib_coverage_matrix_v1.json` 的 `talib_core_version`，当前 `0.8.1`），并在记录环境时校验实际安装版本一致；
- 编译并运行真实 `talib_c_comparison` Criterion benchmark；
- 要求至少存在有效配对结果；
- 阻止超过 TA-Lib 25% 的严重退化；
- 上传 environment + report + machine-readable results artifact。

25% 是**严重退化保护线**，不是最终目标。对于高频核心 watchlist，长期目标仍然是 `Finkit <= TA-Lib`，即 `speedup >= 1.0x`。

## 2026-11-28 最新 TA-Lib 对照

当前本地候选 wheel 对 201 个同名 API × 1K/100K/1M 做了五轮完整复测：共 3,015 个观测，0 API/parity 错误，五轮中位几何平均 1.92375×。按案例取五轮中位后，唯一未严格超过 1.0× 的是 OBV@1M（0.99968×）；另做十轮 OBV 聚焦复测后中位为 1.00731×，属于临界波动。WAD 与 CMOU 的 AVX2 热点优化均经五轮数值和性能对照通过。完整证据见[全量五轮汇总](reports/talib-full-multiround-cmou-avx2-2026-11-28/summary.md)及[最终复核报告](reports/talib-final-performance-2026-11-28.md)。单轮 `--require-each-faster` 仍可能因临界计时在不同 API 间失败；发布前还需完成 WQ101/GTJA191/Alpha360 的独立数值金标，因此目前没有发布新版本。

公式单独比较 32 个指标与 8 条代表公式，独立进程五轮后，120 个案例的逐案例中位比值全部达标（Finkit/对照 < 1）；24 个采样公式均快于对应参考，0 API/parity 错误。详细数据见[五轮汇总](reports/talib-formula-gate-repeat-2026-11-28.md)。
## GTJA Alpha191 面板基准

`cargo bench -p qx-finkit --bench factor_library_bench` 包含固定 250 日 × 16 标的的 GTJA 全库扫描。2026-11-27 本机 Rust release 权益审查前的历史短测覆盖 191 项，当前公开目录为 185 项，需在该范围重新测量；扫描区间 122.49–135.55 ms，中位数 128.22 ms，约 5.96M 因子输出单元/秒。Criterion 与已保存的上一轮基线相比未检出显著变化。公式正确性金标和不同面板尺寸/内存基线仍待补齐，且 GTJA 复合因子没有可直接一一对应的 TA-Lib 整库对照。详细口径见 [GTJA Alpha191](gtja-alpha191.md)。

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
