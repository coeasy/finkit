# MARKETFI 零量车道条件分支（2026-12-03）

## 变更

在 AVX2 MARKETFI 内核中先生成成交量零值掩码。常见的无零值向量直接输出 `(high - low) / volume`；出现零成交量时仍用原安全分母、混合为 0 的路径。输入、输出和数值定义保持不变。

## 验证

- Release Rust `marketfi_vector_path_preserves_zero_volume_and_nan_rows`：通过。
- TA-Lib 全指标 golden suite：通过，1 项。
- 安装 wheel 40 轮交替配对：0 API 错误、0 数值 parity 失败。
- 基线 wheel（含已验收 RVI FMA）：`53c3d3a34f357510c21d84f3fec65149fe854f79cb52b2c5cecf55288d9feeb8`。
- 候选 wheel：`8b77c0d58244ff553625515dfd7e75bd101070a1cca823cefe534620518d9725`。
- 逐轮数据：[`summary.json`](../../.codex-dist-perf/linux-marketfi-zero-paired40/results/summary.json)。

| 输入长度 | 基线中位数 (μs) | 候选中位数 (μs) | 配对延迟变化 | 候选胜出轮次 | 候选相对 TA-Lib 速度比中位数 |
|---:|---:|---:|---:|---:|---:|
| 1K | 0.671 | 0.633 | 快 5.51% | 31/40 | 2.116× |
| 10K | 2.813 | 2.797 | 快 0.53% | 23/40 | 3.697× |
| 100K | 30.737 | 30.002 | 快 2.26% | 29/40 | 3.404× |
| 1M | 1294.607 | 1275.338 | 快 1.63% | 22/40 | 1.018× |

## 严格单 API 计时

再用 `benchmark_talib_current_20round_gate.py` 的单进程 20 轮计时对候选 wheel 独立复核 1K/100K/1M：0 API 错误、0 parity 失败、0 慢观察项；速度比分别为 2.20×、2.21×、1.07×。逐项数据保存在 [`strict-current-20.json`](../../.codex-dist-perf/linux-marketfi-zero-paired40/strict-current-20.json)。该检查只覆盖 MARKETFI，不代表完整 TA-Lib 门通过。
## 决定

保留这个低风险分支优化：四档候选中位数均未回退，1K 有较明显收益；10K 至 1M 的收益较小，逐轮胜率不足以单独证明稳定提升。较早的全量基线曾显示 MARKETFI 长数组慢于 TA-Lib；更新候选已通过上述 MARKETFI 单 API 严格计时，本报告仍不把完整性能门标记为通过，最终 wheel 需重跑全量门禁确认。
