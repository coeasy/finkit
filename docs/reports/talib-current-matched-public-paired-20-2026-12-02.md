# TA-Lib 全量公开接口 20 轮配对门禁（2026-12-02）

## 结果摘要

- 覆盖：201 个公开重叠 API × 1K / 100K / 1M = 603 案例；20 轮候选观测共 12,060 条。
- 参考环境：TA-Lib Python 0.8.1 / C 0.8.1 (Sep 21 2026 16:39:26)；NumPy 2.5.3；平台 Windows-11-10.0.22631-SP0。
- 候选来源：`C:\Users\Administrator\.codex\visualizations\2026\11\26\01a21736-e965-7cc1-9e45-9b4371a729ed\finkit\.codex-dist\cumsum-direct-candidate\finkit\__init__.py`；Finkit 源码 SHA 39de929711e5551ae99ded8d986eeff3d4ff73a3；工作树有未提交变更。
- 当前 Python 包装 SHA-256：`645E53DBEF1A27376567C907B7E8731A87F0C31007E75F74C94AC70A3C14521E`；候选扩展 SHA-256：`96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`。
- 完整扫描文件：baseline 20 份、candidate 20 份；每份 603 行。错误报告：0 份。
- 数值：0 API 错误、0 parity 失败；逐案例几何平均速度比 1.8531×。
- 严格性能门禁：51/603 个案例慢于 TA-Lib；按 1K / 100K / 1M 分别为 48 / 2 / 1。结果未达逐项都快于 TA-Lib 的要求。

## 慢项逐案例

### 1000 输入值

| API | 中位速度比（Finkit / TA-Lib） |
|---|---:|
| WAD | 0.7432× |
| MEDPRICE | 0.7643× |
| CDLTASUKIGAP | 0.7692× |
| AVGPRICE | 0.7701× |
| OBV | 0.7846× |
| NVI | 0.8052× |
| ADR | 0.8272× |
| CDL3OUTSIDE | 0.8322× |
| MIN | 0.8325× |
| MAX | 0.8426× |
| CMF | 0.8429× |
| MIDPOINT | 0.8473× |
| CDLENGULFING | 0.8581× |
| SUB | 0.8588× |
| ADD | 0.86× |
| VWAP | 0.8601× |
| MULT | 0.8607× |
| CDLMATCHINGLOW | 0.8689× |
| LINEARREG_SLOPE | 0.8725× |
| CVI | 0.8727× |
| CMOU | 0.874× |
| ULTOSC | 0.8872× |
| RSI | 0.9009× |
| CDLHIKKAKE | 0.9017× |
| CDL3INSIDE | 0.9068× |
| HA | 0.9076× |
| CDLSTICKSANDWICH | 0.924× |
| LOG10 | 0.9267× |
| LN | 0.9283× |
| ACOS | 0.933× |
| BBANDS | 0.9347× |
| AO | 0.9436× |
| BETA | 0.9524× |
| CDLEVENINGDOJISTAR | 0.9559× |
| ASIN | 0.9581× |
| SIN | 0.9596× |
| COPPOCK | 0.9603× |
| ATAN | 0.965× |
| RVOL | 0.9676× |
| EXP | 0.9735× |
| VAR | 0.9735× |
| TRANGE | 0.9817× |
| SINH | 0.989× |
| TAN | 0.9893× |
| COS | 0.9895× |
| STOCHRSI | 0.9932× |
| WMA | 0.9936× |
| COSH | 0.9995× |

### 100000 输入值

| API | 中位速度比（Finkit / TA-Lib） |
|---|---:|
| ULTOSC | 0.9381× |
| OBV | 0.9959× |

### 1000000 输入值

| API | 中位速度比（Finkit / TA-Lib） |
|---|---:|
| ULTOSC | 0.9838× |

## 测量解释与限制

本次 baseline 与 candidate 指向同一个已安装候选目录，目的是交替测量同一当前实现并统计其相对 TA-Lib 的 20 轮速度；`candidate_latency_reduction` 不代表新旧源码优化收益。速度门禁使用每个案例 20 轮中位数。

当前目录中的候选 `.pyd` 与工作区 Python 包装哈希已核对匹配，但本机尚未成功用当前 Rust 源码重新构建 wheel。因此本报告是候选二进制诊断，不能代替干净构建 wheel 的发布门禁。

Alpha158/360、GTJA、WQ101 等复合因子库无同构 TA-Lib 整库 API，不纳入这 603 项逐项比较；须按各自锁定来源的数值金标、吞吐和面板规模验收。
