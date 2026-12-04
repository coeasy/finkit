# TA-Lib 公共 API 全量单轮诊断（WSL，2026-12-04）

为检查最近候选的全量影响，对同一工作区分别构建的基线与 ERI-AVX2 候选 wheel 各运行一次全部公共重叠 API。每次覆盖 201 个 API × 1K/100K/1M，共 603 项；脚本对每项执行数值和 NaN 掩码比较，并在 API 内做交错重复计时。

## 结果

| Wheel | API 错误 | parity 差异 | 慢于 TA-Lib | 几何平均 speedup |
| --- | ---: | ---: | ---: | ---: |
| 基线 | 0 | 0 | 132/603 | 1.4941× |
| ERI-AVX2 候选 | 0 | 0 | 123/603 | 1.4998× |

候选 wheel SHA-256：`7cdf947d275b6e40bf928b1584ccec657ff8f69688f79c345764392aa0b72a69`。本次单轮候选的最慢项包括 HA@1M 0.56×、MACDFIX@1M 0.67×、CVI@1K 0.69×、SUPERTREND@1K 0.70×、HMA@1M 0.71×、ERI@1M 0.72×、KC@1K 0.75×、SMI@1M 0.75×。

## 限制

环境为 Fedora 44 / WSL2、Python 3.14.10、NumPy 2.5.5、TA-Lib Python/C 0.8.1；wheel 在同一工作区构建。该单轮不是严格 20 轮发布门，不能据此宣称所有 API 快于 TA-Lib。它确认最新候选没有 API 或数值回归，但严格性能门仍未通过。原始结果见[基线](talib-current-wsl-public-single-pair-2026-12-04/baseline/r1.json)和[ERI-AVX2 候选](talib-current-wsl-public-single-pair-2026-12-04/candidate/r1.json)。
