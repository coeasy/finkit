# TA-Lib 性能优化最终复核（2026-11-28）

## 环境与方法

Windows 11 x86_64、Python 3.13.13、NumPy 2.5.3、Rust release、TA-Lib Python/C 0.8.1。速度比定义为 TA-Lib 耗时 / Finkit 耗时，大于 1 表示 Finkit 更快。完整 API 门禁覆盖 201 个同名 API、1K/100K/1M 三种输入；每轮独立启动进程，逐 API 检查数值及 NaN 掩码。

## 五轮完整门禁

五个独立轮次共覆盖 3,015 个配对观测；所有轮次均为 0 API 错误、0 parity 失败。每轮几何平均分别为 1.92327×、1.91493×、1.92511×、1.92833×、1.91595×；按 603 个 API/规模案例取五轮中位数后再算几何平均为 1.92375×。

603 个案例的五轮中位速度比中，只有 OBV@1M 略低于 1：0.99968×，差距约 0.03%，5 轮中 2 轮严格快于 TA-Lib。另做 10 轮单项复测后，OBV@1M 中位为 1.00731×，7/10 轮快于 TA-Lib；性能处于持平边缘，不能把它描述为稳定的大幅领先。

完整五轮原始结果、所有案例中位数与严格慢项明细见[五轮汇总](talib-full-multiround-cmou-avx2-2026-11-28/summary.md)及[机器 JSON](talib-full-multiround-cmou-avx2-2026-11-28/summary.json)。更新后的 20 轮复测见[公式/核心集合](talib-multiround-20-2026-11-30/release-formula-core/summary.md)和[603 项公开 API 集合](talib-multiround-20-2026-11-30/all-current-public-overlap/summary.md)。

## 已接纳的热点优化

| 实现 | 验收方法 | 中位 TA-Lib / Finkit | 结果 |
|---|---|---:|---|
| WAD：AVX2 一次分派后连续计算四根 bar，累加顺序不变 | 5 轮，100K/1M | 1.01724× / 1.31140× | 两档 parity 均通过，5/5 轮快于 TA-Lib |
| CMOU：长序列 14 期 AVX2 滚动分母，异常值和零变动回退兼容路径 | 5 轮，100K/1M | 2.69654× / 1.61741× | 两档 parity 均通过，5/5 轮快于 TA-Lib |
| MOM：避免先清零将由计算覆盖的输出区 | Rust 定向测试与完整门禁 | Python 入口已有原生快路径 | 语义保持；Python 性能改善不能归因于 Rust MOM 函数改动 |

WAD 数据见[五轮聚焦结果](talib-wad-inline-focus-2026-11-28/summary.md)；CMOU 数据见[五轮聚焦结果](talib-cmou-avx2-focus-2026-11-28/summary.md)。

## 已拒绝的 OBV AVX2 候选

为处理全量五轮里 OBV@1M 的 0.99968×边界结果，曾尝试两种大输入 AVX2 路径。符号计算加前缀和候选五轮 parity 全通过，但 1M 中位速度比仅 0.84123×，5/5 轮都慢于 TA-Lib；向量化 delta、保留原顺序累加的候选 1M 中位为 0.99323×，仅 1/5 轮更快。此后又测了保持计算顺序的 8 根展开标量路径：十轮中位为 1.00325×、5/10 轮更快，低于原 4 根展开路径的 1.00731×、7/10 轮更快。三个候选均已撤回，保留原融合标量递推。数据见[前缀和候选五轮](talib-obv-avx2-focus-2026-11-28/summary.md)、[有序 delta 候选五轮](talib-obv-ordered-delta-focus-2026-11-28/summary.md)、[标量路径十轮复测](talib-obv-baseline-focus-2026-11-28/summary.md)和[8 根展开候选](talib-obv-unroll8-focus-2026-11-28/summary.md)。

MOM10 的 262K→1M GIL 释放阈值候选也已撤回：独立十轮 MOM@1M 中位从 1.00704× 降到 1.00341×，更快轮次从 8/10 降到 5/10。见[MOM GIL 阈值候选](talib-mom-gil-1m-focus-2026-11-28/summary.md)。

## 代码回归验证

- `cargo test -p qx-finkit --release`：全套 release 测试通过；3148 个单元测试通过，集成测试通过，doctest 243 通过、6 忽略。
- Python 绑定：180 项通过。
- `cargo fmt --all -- --check`、`git diff --check`、Alpha360 reference 生成器校验和 GTJA Alpha191 生成器校验均通过。
- 首轮 release 测试发现新增 `alpha360_reference` target 未登记在 `core/tests/TEST_INDEX.md`；已补登记并重跑，全量测试通过。

## 发布状态

性能数据是本机 release 候选结果，不是跨硬件承诺。严格的完整五轮中位门禁仍有 OBV@1M 一个接近 1 的临界案例，且 Alpha360、WQ101、GTJA Alpha191 的逐式独立金标尚未全部完成。当前 wheel 仍为 0.6.0，仅用于本地测量；没有创建 0.7.0 tag，也没有向 crates.io、PyPI 或 GitHub 发布。WQ101/GTJA191 的来源与权利声明不等于再分发授权。
