# CDLTASUKIGAP AVX2 百万行路径配对基准（2026-12-04）

## 变更

此前 Tasuki Gap 的 AVX2 分块只在 `65,536 <= n < 500,000` 时启用。候选移除上限，令 `n >= 65,536` 的输入都尝试同一分块路径；AVX2 不可用或输入包含非有限区间时仍按原逻辑回退。

## 验收结果

在 Windows 安装 wheel 上，以 TA-Lib Python/C 0.8.1 对 `CDLTASUKIGAP`、1,000,000 行输入执行 40 轮交替配对：

| 指标 | 基线 | 候选 |
|---|---:|---:|
| 中位延迟 | 2,069.05 μs | 1,492.55 μs |
| 相对基线延迟变化 | — | 降低 30.14% |
| 候选较 TA-Lib speedup | — | 1.505× |
| 候选胜出轮数 | — | 39/40 |
| API 错误 / parity 失败 | — | 0 / 0 |

配对原始结果：[summary.json](talib-cdltasukigap-avx2-1m-windows-paired-40-2026-12-04/summary.json)。本候选保留。Windows 定向收益不能替代 Linux 安装 wheel 的全量严格门禁；当前全量发布门仍未通过。
