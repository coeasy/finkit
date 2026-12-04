# WCLPRICE AVX2+FMA 优化（2026-12-01）

## 方案和验证

WCLPRICE 的 AVX2 核心原先分开计算 `2 * close` 与 `high + low` 后再相加。新增 AVX2+FMA 快路，将乘加合并为一条 FMA；不支持 AVX2+FMA 的 CPU 继续使用原 AVX2/标量实现，向量尾部仍使用原运算顺序。

基线与候选 wheel 交替配对 20 轮，输入 1K、100K、1M。0 API 错误、0 TA-Lib parity 失败。Rust 针对性回归 `cargo test --offline --release -p qx-finkit test_wclprice`：2 passed。

## 结果

| 行数 | 基线中位数 | 候选中位数 | 配对中位延迟变化 | 候选更快轮数 | TA-Lib/Finkit |
|---:|---:|---:|---:|---:|---:|
| 1K | 0.742 us | 0.738 us | -0.1%（无稳定差异） | 10/20 | 0.684x |
| 100K | 28.491 us | 27.969 us | 降低 2.1% | 15/20 | 0.957x |
| 1M | 899.195 us | 870.334 us | 降低 4.0% | 14/20 | 0.847x |

保留该快路：中长输入有稳定收益，短输入没有明显回退。三档仍慢于 TA-Lib；本项优化不意味着整库性能门通过。最新完整 20 轮全量门禁尚未包含此项改动，需在后续收敛后重跑。

[机器可读配对结果](talib-wclprice-fma-paired-20-2026-12-01/summary.json)。
