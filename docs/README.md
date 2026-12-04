# Finkit Documentation

This directory is the canonical documentation set for Finkit.

Finkit is a Rust-powered quantitative finance engine for technical analysis, reusable formulas, factor graphs, streaming computation, feature engineering, and research workflows. The latest public GitHub Release is **v0.6.0**. See the [release page](https://github.com/coeasy/finkit/releases/tag/v0.6.0) for downloadable assets and package details.

## Start here

Choose the path that matches your goal:

| Goal | Start with |
| --- | --- |
| Understand the product | [Product overview](product-overview.md) |
| 中文产品介绍 | [中文产品说明](product-overview-zh.md) |
| 宣传/项目介绍素材 | [中文宣传文稿](promotion-zh.md) |
| 评估竞品与性能优势 | [竞品对比与超越路线](competitive-positioning-zh.md) |
| 查看性能发布门槛与校准数据 | [Architecture v3 基准](benchmark-baselines/architecture-v3-installed-wheel.json) |
| Install and calculate something | [Getting started](getting-started.md) |
| Verify install/release assets | [Installation](installation.md) |
| Prepare or audit a release | [Release checklist](release-checklist.md) |
| Track the v0.4.0 panel API release | [v0.4.0 release checklist](release-checklist-0.4.0.md) |
| Track the v0.5.0 user-supplied factor library release | [v0.5.0 release checklist](release-checklist-0.5.0.md) |
| Track the v0.6.0 paper-style panel operator release | [v0.6.0 release checklist](release-checklist-0.6.0.md) |
| Review Alpha158 / Alpha360 / classic library implementation status | [Factor libraries completion plan](FACTOR_LIBRARIES_COMPLETION_PLAN_2026-11-26.md) |
| Review the earlier Linux TA-Lib strict gate | [Linux 5af7c808 gate report](reports/talib-pr-head-5af7-linux-gate-20-2026-12-02.md) |
| Review earlier TA-Lib gate snapshots | [51b415c gate](reports/talib-pr-head-51b415c-linux-gate-20-2026-12-02.md), [87d7200 gate](reports/talib-pr-head-87d7200-linux-gate-20-2026-12-02.md), [r28 public gate](reports/talib-r28-public-gate-20-2026-12-02.md), [r28 core gate](reports/talib-r28-release-core-20-2026-12-02.md) |
| 盘点经典因子库并查看统一接入路线 | [经典因子库接入范围与实施路线](CLASSIC_FACTOR_LIBRARIES_2026-11.md) |
| Use the experimental GTJA Alpha191 catalog | [GTJA Alpha191 API and semantics](gtja-alpha191.md) |
| Fit classic portfolio factor models | [Python guide: portfolio factor-return models](python.md#portfolio-factor-return-models) |
| Inspect factor-model definitions and data boundaries | [Portfolio factor-return models](factor-models.md) |
| 查看 TA-Lib 慢项逐项分析与统一优化落地计划 | [因子与公式性能优化计划（2026-11）](factor-formula-optimization-2026-11.md) |
| Learn the end-to-end APIs | [Complete usage guide](usage.md) |
| Use Python | [Python guide](python.md) |
| Use the CLI | [CLI guide](cli.md) |
| Understand language/package status | [Language bindings](language-bindings.md) |
| Build factor/runtime workloads | [Runtime and factors](runtime-and-factors.md) |
| Understand research architecture | [Factor research architecture](factor-research-architecture.md) |
| Diagnose failures | [Troubleshooting](troubleshooting.md) |
| 查看当前架构与重构总纲 | [架构、开发细节与分层重构总纲 V5](FINKIT_ARCHITECTURE_AND_REFACTOR_PLAN_V5.md) |
| 查看历史全链路审查记录（2026-10-13） | [架构审查与发布整改](ARCHITECTURE_REVIEW_AND_REFACTOR_PLAN_2026-10-13.md) |
| 查看因子库计划、实施进度与授权边界 | [Alpha158 / Alpha360 / 经典因子库实施计划](FACTOR_LIBRARIES_COMPLETION_PLAN_2026-11-26.md) |
| 查看当前项目功能、架构与重构建议 | [项目功能、架构与重构审查（2026-10-23）](PROJECT_FUNCTIONALITY_ARCHITECTURE_REVIEW_2026-10-23.md) |
| 查看项目架构、开发细节问题与分阶段优化方案（2026-10-26） | [架构与重构方案（2026-10-26）](PROJECT_ARCHITECTURE_DETAILED_REVIEW_AND_REFACTOR_PLAN_2026-10-26.md) |
| 查看 TA-Lib 全量兼容、五种公式系统与逐项性能重构路线 | [TA-Lib parity 与公式方言重构方案](TA_LIB_PARITY_AND_FORMULA_DIALECT_REFACTOR_PLAN_2026-10-23.md) |
| 查看 Tree / Plan 入口边界 | [公式入口矩阵](architecture/formula-entry-matrix.md) |
| 查看核心工作流与端到端覆盖 | [核心工作流矩阵](architecture/workflow-matrix.md) |
| 查看当前实现状态（可信矩阵） | [架构现状矩阵](architecture/status-matrix.md) |
| 查看 core 模块边界与变更影响 | [Core 模块边界](architecture/core-module-boundaries.md) |

## Product model

Finkit is organized around one core idea: **financial semantics should be canonical and reusable across execution modes and languages.**

```text
Indicators / Formula / Factors / Streaming
                 │
                 ▼
        canonical kernels + plans
                 │
                 ▼
            Unified Runtime
                 │
        ┌────────┴────────┐
        ▼                 ▼
    Features          Research
        │                 │
        └────────┬────────┘
                 ▼
Rust / Python / CLI / native bindings / WASM
```

The project is a calculation/research engine, not an OMS, brokerage connector, exchange gateway, matching engine, or turnkey live-trading platform.

## Correctness model

Two properties are contracts rather than aspirations:

1. **Warm-up composability** — a rolling indicator's leading NaN warm-up run must not poison downstream composition. `MA(MA(CLOSE,5),9)` and `DEA:=EMA(DIF,9)` produce valid values. For fully-finite input the behavior stays bit-for-bit unchanged.
2. **Multi-path agreement** — tree, bytecode, and compiled-plan execution (plus JIT/SIMD when enabled) must return the same numbers for the same input.

Path agreement alone is not evidence of correctness: two paths that are wrong in the same way still agree. Numerical gates therefore pair agreement with **absolute-property assertions** (exact finite-value counts, identities, non-degeneracy) and **duplicate-implementation cross-checks**. Details in [formula-runtime-contract.md](formula-runtime-contract.md) §3.1–§3.2.

## Published v0.6.0 contract

The `v0.6.0` GitHub Release is the latest public distribution. It adds
paper-style conditional expressions, `SIGNEDPOWER`, scalar-window `MIN` /
`MAX`, sample rolling `STDDEV`, and dotted identifiers to the caller-owned
panel expression path. It retains the caller-owned factor libraries and
Qlib-compatible Alpha158 / Alpha360 APIs shipped earlier. The published
public source tree and package do not include the WorldQuant 101 formula corpus
or a built-in catalog. Redistribution rights have not been confirmed. See
[the WQ101 notice](NOTICE-WQ101.md).

## Ongoing architecture work

The active next-release work expands the reusable runtime and factor-research stack. The key architectural changes include:

- typed, deterministic `ArtifactHash` identity;
- `FactorPlan` execution through the shared `UnifiedRuntime` boundary;
- `DirtyRange` invalidation with explicit input-dirty, affected-output, and historical recompute ranges;
- local execution only for dependency chains that are proven incremental, fixed-lookback, and time-series safe;
- conservative full fallback for cross-sectional, dynamic-lookback, or unknown execution contracts;
- retained materializations for caller-owned range/into updates;
- reuse-first Factor Research integration built on canonical returns/statistics/regression/rank/risk/calendar infrastructure.

These capabilities remain in development and are not claimed as published v0.6.0 assets.

## Multi-language validation model

Finkit distinguishes five states:

1. **source exists**;
2. **CI validated**;
3. **package candidate**;
4. **GitHub Release asset**;
5. **public registry package**.

The expanded multi-language workflow includes target-specific validation paths for Go/CGO, .NET, WASM, Android, iOS, Node.js, Java/JNI, C/C++, Rust/CLI, and Python packaging.

A target is only considered CI validated after its final-head job actually runs and passes. A green job from another SHA is not evidence for the current release candidate.

## User guides

| Document | Purpose |
| --- | --- |
| [getting-started.md](getting-started.md) | Fast path from installation to verified calculations |
| [installation.md](installation.md) | Release assets, prerequisites, source builds and installation verification |
| [usage.md](usage.md) | End-to-end usage patterns and data/runtime conventions |
| [python.md](python.md) | ABI3 wheels, NumPy, `CompiledFormula`, pandas and troubleshooting |
| [cli.md](cli.md) | CLI input formats and indicator/formula/streaming commands |
| [language-bindings.md](language-bindings.md) | Binding, package-candidate and publication support matrix |
| [runtime-and-factors.md](runtime-and-factors.md) | Unified Runtime, FactorPlan, DirtyRange, dependency safety and reuse |
| [troubleshooting.md](troubleshooting.md) | Failure isolation across install/runtime/native build paths |
| [indicators.md](indicators.md) | Human-readable indicator reference |
| [features.md](features.md) | Feature engineering API/module guide |
| [quant-evaluation.md](quant-evaluation.md) | Shared returns/risk/performance evaluation stack and its per-language surface |

Binding-specific source guides also live with their implementations, including `ffi/go-binding/README.md`, `ffi/dotnet-binding/README.md`, `ffi/android-binding/README.md`, `ffi/ios-binding/README.md`, and `wasm/README.md`.

## Formula system

| Document | Purpose |
| --- | --- |
| [formula.md](formula.md) | Formula syntax, evaluation and debugging guidance |
| [formula/grammar.md](formula/grammar.md) | Core formula grammar |
| [formula/pine-grammar.md](formula/pine-grammar.md) | Supported Pine grammar subset |
| [formula/custom-formula-examples.md](formula/custom-formula-examples.md) | Worked examples of user-defined formulas: composable components, named channels, control flow, parameterised templates, streaming + checkpoints, dialects, `DRAW`, compiled-scan `eval_last` |
| [formula-runtime.md](formula-runtime.md) | Persistent compiled plans and incremental execution |
| [formula-runtime-contract.md](formula-runtime-contract.md) | Ownership, `eval_range`, `eval_last`, append, warm-up composability, multi-path agreement and concurrency semantics |
| [formula-templates.md](formula-templates.md) | Reusable formula patterns |
| [formula-talib-contract.md](formula-talib-contract.md) | The formula runtime / TA-Lib catalog split: what "catalog entry" vs "runtime-registered" vs "numerically verified" each claim |
| [formula-performance.md](formula-performance.md) | Formula optimization and benchmark notes |
| [factor-formula-performance.md](factor-formula-performance.md) | **Current plan** — strict per-case TA-Lib target and Alpha158/Alpha360 workload measurements |
| [migration/pine-to-finkit.md](migration/pine-to-finkit.md) | Pine migration guidance and semantic boundaries |

For exact supported functions and Pine mappings, prefer generated catalogs over hard-coded counts or compatibility percentages.

## API and architecture

| Document | Purpose |
| --- | --- |
| [api-reference.md](api-reference.md) | Public API overview |
| [api-reference-zh.md](api-reference-zh.md) | 中文 API 参考 |
| [core-contracts.md](core-contracts.md) | ComputePlan, FactorPlan, MarketFrame and registry contracts |
| [function-schema.md](function-schema.md) | Versioned machine-readable function schema |
| [architecture/overview.md](architecture/overview.md) | Crate/binding architecture |
| [architecture/dataflow.md](architecture/dataflow.md) | Batch, streaming, formula and binding data flow |
| [architecture/formula-engine.md](architecture/formula-engine.md) | Formula parser/compiler/runtime internals; default backend and entry-point matrix |
| [architecture/formula-entry-matrix.md](architecture/formula-entry-matrix.md) | Per-entry Tree/Plan backend governance and range/last/into/string-literal support |
| [architecture/numerical-semantics.md](architecture/numerical-semantics.md) | Per-domain NaN/Infinity policy, the two zero bands, input bounds and warm-up contracts |
| [architecture/runtime-and-cache-contract.md](architecture/runtime-and-cache-contract.md) | Cache capacity/key/eviction/clear/threading contract and the DirtyRange safety rule |
| [architecture/status-matrix.md](architecture/status-matrix.md) | Trusted implementation-status matrix (compiles / tested / parity / CI / release) |
| [ARCHITECTURE_REVIEW_AND_REFACTOR_PLAN_2026-10-13.md](ARCHITECTURE_REVIEW_AND_REFACTOR_PLAN_2026-10-13.md) | Current feature/architecture review and staged refactor plan |
| [factor-research-architecture.md](factor-research-architecture.md) | Reuse-first Factor Research / Alphalens-style / multi-factor / portfolio architecture |
| [ffi/memory-contract.md](ffi/memory-contract.md) | C ABI ownership/lifetime contract |
| [ffi/error-codes.md](ffi/error-codes.md) | Cross-language/native error codes |

## Performance and engineering quality

| Document | Purpose |
| --- | --- |
| [competitive-positioning-zh.md](competitive-positioning-zh.md) | 竞品能力矩阵、可证明优势与超越路线 |
| [benchmark-results.md](benchmark-results.md) | Current benchmark/evidence summary |
| [BENCHMARK_VS_TALIB.md](BENCHMARK_VS_TALIB.md) | TA-Lib comparison and reproducibility contract |
| [talib-efficiency-deep-dive-zh.md](talib-efficiency-deep-dive-zh.md) | 效率深度对比：测量方法学、非 ✅ 行分类、负结果目录、仍未解决项 |
| [ha-avx2-crossover-2026-11-28.md](reports/ha-avx2-crossover-2026-11-28.md) | Heikin–Ashi AVX2 crossover 五轮复测数据 |
| [BENCHMARK_REPORT.md](BENCHMARK_REPORT.md) | Checked-in historical benchmark snapshot |
| [finkit-outperform-talib-architecture-v3.md](finkit-outperform-talib-architecture-v3.md) | **Live spec** — the speedup semantics `scripts/benchmark_talib_arch_v3_gate.py` encodes |
| [finkit-vs-talib-performance-optimization-plan.md](finkit-vs-talib-performance-optimization-plan.md) | **Live spec** — backs `scripts/apply_talib_performance_plan.py` |
| [FUZZING.md](FUZZING.md) | Fuzz targets and crash reproduction |
| [development.md](development.md) | Build, test, benchmark, package and CI workflow |

Benchmark values are measured snapshots, not universal latency/throughput guarantees. Re-run the benchmark harness on the target CPU/compiler/runtime before making production commitments. The scheduled `competitive-benchmark.yml` workflow produces commit-bound TA-Lib evidence; it complements, rather than replaces, correctness and regression gates in normal PR CI.

## Current refactor baseline

**There is exactly one execution baseline:
[`FINKIT_ARCHITECTURE_AND_REFACTOR_PLAN_V5.md`](FINKIT_ARCHITECTURE_AND_REFACTOR_PLAN_V5.md).**
Everything that used to sit beside it as a competing or dated plan has been
moved out of the working tree (see below); nothing here is a second baseline.

| Document | Purpose |
| --- | --- |
| [FINKIT_ARCHITECTURE_AND_REFACTOR_PLAN_V5.md](FINKIT_ARCHITECTURE_AND_REFACTOR_PLAN_V5.md) | 架构与实现背景总纲 —— 分层架构地图、开发细节、V4 遗留项基线核验 |
| [PROJECT_FUNCTIONALITY_ARCHITECTURE_REVIEW_2026-10-23.md](PROJECT_FUNCTIONALITY_ARCHITECTURE_REVIEW_2026-10-23.md) | 最新项目审查快照（`5252c15b` / `v0.3.1`）—— 功能地图、端到端判断、覆盖统计可信度与后续重构建议 |
| [PROJECT_REVIEW_AND_REFACTOR_PLAN_2026-10-18.md](PROJECT_REVIEW_AND_REFACTOR_PLAN_2026-10-18.md) | 历史审查快照 —— 以 2026-10-18 候选工作树和当时的 CI 状态为准，不代表当前 release |
| [benchmark-baselines/architecture-v3-installed-wheel.json](benchmark-baselines/architecture-v3-installed-wheel.json) | Architecture v3 安装 wheel 性能门槛的三次独立 Actions 基准与 10% 非回归容差 |
| [ARCHITECTURE_REVIEW_AND_REFACTOR_PLAN_2026-10-13.md](ARCHITECTURE_REVIEW_AND_REFACTOR_PLAN_2026-10-13.md) | 历史审查记录 —— 三轮逻辑/贯通核查、整改进展、发布验证及当时限制 |

## Deleted from the working tree — recoverable from git history

Dated audits, completed plans and roadmap proposals are **not** kept in the
working tree. A dated snapshot is not a description of current behaviour, and a
completed plan left in place reads as an open work item. Every one of them is
permanent in git history and recoverable by name:

```bash
git log --diff-filter=D --name-only -- <path>   # find the deleting commit
git show <commit>^:<path>                       # read the file
```

| Deleted | Date deleted | What it recorded |
| --- | --- | --- |
| `docs/FINKIT_ARCHITECTURE_AND_OPTIMIZATION_PLAN_V4.md` | 2026-10-10 | 27 轮全链路审计原始记录与方法学（历史证据来源，非执行基线） |
| `docs/refactor-plan-2026-09-21.md` | 2026-10-10 | 用户已确认的产品边界与定调（不做回测/选股、JIT/`eval_simd` 冻结）与方法论记录 |
| `docs/runtime-carrier-adoption-plan-2026-09-20.md` | 2026-10-10 | R2/R3/R4 声明式载体落地规格（**已完成**：R1–R4 收敛，平行轨道 5 crate 已删除） |
| `docs/talib-0.8.0-coverage-audit-2026-09-19.md` | 2026-10-10 | TA-Lib Python 0.8.0 public-surface gap audit |
| `docs/competitive-analysis/`（9 篇，2026-09-23） | 2026-10-10 | 竞品综合对比、全景图、计算库/公式系统/因子研究深挖、战略排序、差距分析、全量收敛方案、落地计划 |
| `docs/chan-visualization-roadmap-zh.md` | 2026-10-10 | 缠论可视化路线图 |
| `docs/chart-improvement-plan-zh.md` | 2026-10-10 | 图表能力改进计划 |
| `docs/gpu-rendering-architecture-zh.md` | 2026-10-10 | GPU 渲染架构设想 |
| `docs/market-calendar-adapters-zh.md` | 2026-10-10 | 交易日历适配器方案 |

The architecture review maintains **current behavior contracts** in the tree:

| Contract | Purpose |
| --- | --- |
| [architecture/status-matrix.md](architecture/status-matrix.md) | 可信实现状态矩阵：可编译 / 专项测试 / parity / CI target / 发行，五态分列，不塌缩成完成度百分比 |
| [architecture/numerical-semantics.md](architecture/numerical-semantics.md) | 分域 NaN/Infinity 策略、两个零判定带宽、输入边界与 warm-up 合同 |
| [architecture/runtime-and-cache-contract.md](architecture/runtime-and-cache-contract.md) | 缓存容量/key/淘汰/清理/线程合同与 DirtyRange 安全规则 |

Superseded **architecture/refactor** plans were archived until 2026-10-05 and
are now **deleted from the working tree**; git history keeps every one of them
permanently (see `CHANGELOG.md`, twelfth pass). Keeping a directory whose own
index marked every entry "Superseded" cost a reader more than it saved: the
documents described modules that no longer exist
(`runtime_engine.rs`, the parallel `crates/finkit-*` track) and quoted numbers
that later rounds moved on from. `git log --diff-filter=D -- docs/archive/`
recovers any file by name.

## Generated source of truth — do not delete

The following files are generated or machine-readable contracts and are intentionally retained:

- `indicator_registry.json` — canonical indicator registry snapshot;
- `generated/indicators.md` — generated indicator catalog;
- `generated/streaming-indicators.md` — generated streaming registry;
- `generated/formula-functions.md` — generated formula function list;
- `generated/features.md` — generated feature matrix;
- `generated/error-codes.md` — generated error-code reference;
- `generated/pine-compatibility.md` — generated Pine compatibility matrix;
- `generated/version-matrix.md` — generated release/version matrix;
- `benchmark-baseline.json` — performance-gate baseline where used by CI/scripts.

`scripts/gen_ssot_docs.py --check`, `scripts/check_versions.py`, and `scripts/check_docs_links.py` protect these contracts.

## Documentation rules

Active documentation should not contain:

- completed release plans presented as current product behavior;
- stale PR/progress snapshots;
- duplicate implementation notes when a canonical guide exists;
- unverified public-registry install commands;
- hard-coded capability counts already available from SSOT;
- examples that call APIs absent from the relevant binding;
- CI package candidates written as if they are published distributions;
- performance numbers presented as universal guarantees;
- incremental-execution claims that ignore range-safety constraints.

When code or release behavior changes:

1. update the user-facing guide that owns the behavior;
2. update root README / product overview if the product contract changes;
3. update binding-specific docs together with package metadata;
4. regenerate SSOT docs instead of hand-editing generated files;
5. run link/version/SSOT checks;
6. distinguish source, CI validation, candidates, release assets, and public packages;
7. verify every public API used in an example exists in that binding.

Recommended validation:

```bash
python scripts/check_versions.py
python scripts/gen_ssot_docs.py --check
python scripts/check_docs_links.py
cargo fmt --all -- --check
cargo test --workspace --doc --locked
```

_Last product/documentation review: 2026-11-27. Workspace and latest published distribution: v0.6.0._
