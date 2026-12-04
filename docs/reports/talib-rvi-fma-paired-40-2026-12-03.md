# RVI 长递推 FMA 配对结果（2026-12-03）

## 结论

保留 RVI 有限值长序列路径的 x86_64 FMA 专用递推。该优化在 10K、100K、1M 输入上分别降低中位延迟 18.71%、18.86%、18.16%，各档有 39/40、39/40、40/40 轮胜出。1K 输入慢 0.54%，18/40 轮胜出；短序列路径维持原实现，不因该优化改动。候选在四种规模仍慢于 TA-Lib，因此该局部优化不能关闭 TA-Lib 发布门。

## 方法

- 平台：Linux x86_64，Release manylinux wheel。
- 对照：已接受基线 wheel `b58fd7e11443c8eb631f6cec359e6be5dc8466c9775e5f7832fbfd1375daccf2`；候选 wheel `53c3d3a34f357510c21d84f3fec65149fe854f79cb52b2c5cecf55288d9feeb8`。
- 40 轮交替配对，RVI 参数默认；输入长度 1K、10K、100K、1M。
- 候选仅在 CPU 支持 FMA 时对有限输入的长递推使用硬件 FMA；短序列、非有限输入和不支持 FMA 的 CPU 使用既有实现。
- 原始逐轮结果：[`summary.json`](../../.codex-dist-perf/linux-rvi-fma-paired40/results/summary.json)。

## 结果

| 输入长度 | 基线中位数 (μs) | 候选中位数 (μs) | 延迟变化 | 候选胜出轮次 | 候选相对 TA-Lib 中位速度比 |
|---:|---:|---:|---:|---:|---:|
| 1K | 4.803 | 4.829 | 慢 0.54% | 18/40 | 0.761× |
| 10K | 44.386 | 36.091 | 快 18.71% | 39/40 | 0.938× |
| 100K | 457.469 | 371.992 | 快 18.86% | 39/40 | 0.942× |
| 1M | 5462.608 | 4434.948 | 快 18.16% | 40/40 | 0.850× |

40 轮中 API 错误 0、数值 parity 失败 0。1K 表格按展示的两侧中位延迟计算慢 0.54%；逐轮归一化统计字段为慢 0.23%。候选在全部规模的 TA-Lib 速度比低于 1×，即仍未达到“所有因子快于 TA-Lib”的发布目标。

## 正确性验证

- `cargo test -p qx-finkit --release rvi_rolling_variance_matches_materialized_reference`：通过，1 项。
- `cargo test -p qx-finkit --release --test golden_talib_tests golden_talib_suite::golden_talib_all_indicators -- --exact`：通过，1 项。

## 决定

接受长序列 FMA 局部优化并保留短序列原路径。随后必须在汇总候选 wheel 上重跑完整 TA-Lib 发布门；在逐项严格性能门、API/parity、跨平台与发布检查全部通过前，不发布新版本。
