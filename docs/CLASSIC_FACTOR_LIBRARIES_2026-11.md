# 经典因子库接入范围与实施路线（2026-11）

本文回答“还能接入哪些经典因子库，以及能否统一让用户调用”。结论是：**可以把主要公开研究库接入 Finkit，但不能把所有因子文献视为一份有边界的公式清单**。实现前需区分逐证券公式、特征集、学术信号/数据集、组合收益因子模型；它们的数据、计算轴、时间频率和许可条件不同。

## 1. 当前代码覆盖

| 家族 | 典型内容 | 当前接入状态 | 仍需完成 |
|---|---|---|---|
| 技术指标算子 | TA-Lib 重叠、动量、统计、成交量、蜡烛图及额外指标 | Rust/Python 公共 API 已覆盖 201 个 TA-Lib 同名入口；commit `8d23cea` 的 2026-11-30 Linux 安装 wheel 20 轮门禁未通过 | 0 API 错误、0 parity 失败；全部公共重叠项 603 个中位案例有 252 项慢于 TA-Lib，几何均值中位数 1.2238×；公式/核心组另有 66 项慢。其后加入的 AVX2+FMA ATR/NATR 候选还未经过正式 20 轮 CI。性能优化仍是发布阻塞项，不能宣称全项更快。CI 结果以 PR 工作流为准 |
| Qlib 特征集 | Alpha158、Alpha360 | Rust、Python、CLI 矩阵 API 已接入，列顺序固定；Alpha158 有 Qlib 逐列对照；Alpha360 固定提交 5435523 的 61×360 参考夹具逐格验证 | 保持上游版本、列定义及数值金标；许可记录以 Qlib 当前 MIT LICENSE 为准 |
| 公式化价量 alpha | WorldQuant 101 / Kakushadze《101 Formulaic Alphas》 | 因再分发权利未确认，公式目录及内置调用入口从公开版本移除；用户自有公式仍可通过自定义 catalog 调用 | 获得明确再分发授权后，才恢复公式实现、逐式金标和公开内置入口；来源声明不等于授权 |
| 券商短周期价量 alpha | GTJA Alpha191（当前 185/191 项公开） | 191 项面板目录及 Rust/Python 接口已接入 | 逐项独立数值金标与语义歧义审计尚未完成；原研报和再分发权利状态仍需单独核对 |
| 学术横截面特征 | Open Source Asset Pricing / OpenAP | Python 可选上游连接器已接入，可读 predictor、组合收益及目录 | 固定 release/schema，并为可获取的 predictor 建版本化 catalogue；需要从原始数据重算的特征仍依赖有权使用的 CRSP/Compustat 等点时数据。OpenAP 是可增长的学术复现集合，不等于收录全部论文因子 |
| 全球学术因子数据 | Jensen–Kelly–Pedersen (JKP) Global Factor Data：论文目录 153 个特征、13 个主题、93 个国家；当前上游可扩展到更多特征 | Python `load_jkp_dataset()` 可读取调用者下载的因子收益、组合收益、行业和 WRDS 派生表，并附带种类、版本、来源与许可元数据 | 仅本地读取，不下载或打包上游数据；公共预计算组合标记 CC BY-NC 4.0，WRDS 派生数据仍受用户数据源条款限制；在线目录发现和组合重建尚未实现 |
| 组合收益因子模型 | Fama–French 3/5/6、Carhart 4、Hou–Xue–Zhang q4/q5、Stambaugh–Yuan 4、Fung–Hsieh 7 | 规范因子列目录、通用 OLS 暴露拟合、French/AQR 本地数据读取器已接入 | 官方文件获取/版本校验、日历对齐及模型形成/组合构造流程仍需数据源契约；本地模型项只对给定收益序列拟合暴露 |
| AQR 因子数据 | BAB、HML Devil、QMJ 组合、Value and Momentum Everywhere、Momentum indices | 现有 AQR 文件读取器和通用 factor exposure API 可直接承载 | AQR 每个数据集的列定义、市场范围、频率及计算口径不同；应先固定逐数据集 schema，再提供命名的高层快捷接口 |
| Amihud 非流动性 | 日收益绝对值 / 美元成交额的均值 | 已增加 `factor_library("amihud")`，可在面板上计算 `ILLIQ_21D` 和 `ILLIQ_252D`；零/无效成交额按无效观测略过 | 论文使用年度可得交易日均值；21/252 日滚动窗口是显式的 Finkit 口径。需保持成交额币种、复权收益和缺失/停牌处理一致。[Amihud (2002)](https://doi.org/10.1016/S1386-4181(01)00024-6)。Pástor–Stambaugh 市场流动性风险因子尚未实现。 |

> `Alpha101` 通常指《101 Formulaic Alphas》/WorldQuant 101 这一套，不应作为另一套 101 条内容重复注册。Qlib Alpha158 与 Alpha360 是特征集合；OpenAP 是可更新的研究数据集；Fama–French、AQR、q-factor 等主要是组合因子收益或暴露模型。它们都能有统一发现入口，但不能强行塞进同一种执行语义。

## 可纳入的经典家族清单

“全部”限定为项目锁定来源、版本、输入契约和验收样例的 catalog；学术 factor zoo 会持续增加、复用和修订，不能宣称穷尽所有论文。后续建议按以下目录逐批实现：

这意味着可以做到**将选定的经典公开库完整接入并提供统一发现/调用入口**；不能诚实承诺“把世界上所有因子论文全部实现”。例如，Ken French 数据库同时发布因子序列和多种按规模、账面市值比、盈利能力、投资分组的组合；AQR 与 JKP 提供按论文定义整理的跨市场组合因子；OpenAP 提供可更新的学术信号和测试资产。这些都可纳入固定 schema 的数据源适配，但“读取论文数据”不等于从原始证券与财务数据独立重建组合。优先将有固定 ID、正式来源和可验证样例的整套目录做完，再让用户通过自定义 catalog 接入其有权使用的研究集。

| 优先级 | 家族 / 代表信号 | Finkit 中适合的接口 | 主要依赖与边界 |
|---|---|---|---|
| 已接入 / 权利暂缓 | Qlib Alpha158、Alpha360、GTJA Alpha191；WorldQuant 101 暂缓公开 | `feature_set(...)` / `factor_library(...).evaluate_panel(...)` | Alpha360 和 GTJA191 仍需补独立参考；WorldQuant 101 在取得明确再分发授权前不公开公式或内置目录 |
| 已有底座，按数据集扩充 | OpenAP predictor catalog、Ken French 市场/规模/价值/盈利/投资/动量及 6/25/32 组合 | 固定版本的 source connector 与规范数据表 | 公开文件可读取；要重算信号和组合形成仍需授权的历史证券、会计和退市数据 |
| 已有底座，增加快捷目录 | AQR BAB、QMJ、HML Devil、Value and Momentum Everywhere、Time-Series Momentum | `load_aqr_dataset()` + 数据集 ID/schema manifest + 暴露拟合 | 每套市场、频率、单位、修订时间和使用条款单独核对，不将通用读取器冒称公式重建 |
| 已接入本地文件适配，后续补在线发现 | JKP Global Factor Data：论文目录 153 个特征、13 个主题、93 个国家/4 个地区，并记录当前上游扩充项 | `load_jkp_dataset(path, dataset_kind=..., revision=...)`；因子收益、排序组合、行业、stock-level 与 firm-characteristic 文件分开标记 | 数据页标注预计算数据 CC BY-NC 4.0，分析代码 MIT；stock-level 数据需 WRDS。适配器不下载/打包数据，在线目录和作品集重算仍待开发 |
| 分阶段实现 | Jegadeesh–Titman 动量、短/长期反转、低波动率、盈利能力/投资质量组合；Hou–Xue–Zhang q5；Stambaugh–Yuan Mispricing；DGTW characteristic benchmarks；Green–Hand–Zhang / OpenAP predictor catalog | 组合收益 `factor_model` / 数据源适配器，与单证券特征分层 | 需要固定论文版本、形成时点、断点、组合权重和点时基本面数据；OpenAP 等已发布数据可先接数据目录，再在授权输入上提供重算器 |
| 可纳入固定论文目录 | Sloan 应计；Novy-Marx 毛利率；Cooper–Gulen–Schill 资产增长；Piotroski F-score；52 周高点；行业动量；短期/长期反转；股票发行/稀释；特质波动率 | `factor_library()` 单证券特征或面板计算器，按输入字段和披露时间注明可用性 | 价格成交类大多可由 OHLCV 派生；会计类须用点时披露数据并处理重述、退市与复权。组合收益需单独实现排序、权重、再平衡和交易成本口径 |
| 多资产与横截面风险目录 | AQR BAB、QMJ、Value and Momentum Everywhere、时间序列动量/趋势、carry；Hou–Xue–Zhang Replicating Anomalies；OpenAP / Green–Hand–Zhang predictors | 有稳定来源版本的目录适配器、因子收益模型及通用暴露拟合 | 组合回报文件可适配读取；逐股票重建需要对应市场的价格、基本面、期货或利率数据。不能把官方已发布组合收益误标成 Finkit 从原始数据独立复现 |
| 流动性与微观结构 | Amihud ILLIQ、Pástor–Stambaugh 流动性风险、Roll spread、Corwin–Schultz spread、Kyle lambda、zero-trading / turnover | `liquidity` 家族的面板特征和组合模型 | Amihud、Roll、Corwin–Schultz 可用日线近似并明确估计口径；Kyle lambda、Pástor–Stambaugh 风险因子及更可信的价差/冲击估计需要逐笔成交、报价、市场聚合或额外回归输入 |
| 中国股票市场扩展 | GTJA Alpha191；公开可核对的中证风格/行业因子序列；CNE5 等供应商风险模型只保留授权适配位 | GTJA 的面板公式 API、公开序列 adapter、用户自定义风险暴露接口 | 不将供应商专有定义和系数重新发布；中国市场财务因子同样必须按 A 股报告可得日处理，避免未来数据泄漏 |
| 仅接用户自有授权数据 | Barra/MSCI、Bloomberg、FactSet、WorldQuant BRAIN 等商业库 | generic catalog/data adapter 或自定义 OLS | 不复制、重建或发行供应商专有定义、参数或历史数据 |

因此，可以把上表明确列出的开放研究库和公开数据适配逐项接入，并统一发现/调用方式；无法承诺把所有已发表因子一次性穷尽。对缺少许可数据或唯一公式来源的库，用户可通过通用接口提供其有权使用的数据，Finkit 负责稳定的字段契约、时间对齐和计算 API。

## 2. 优先补齐的经典家族

### P0：已有库的正确性、性能和发行收口

1. 对 Alpha158/360 固定上游版本、列序、NaN/预热及 Qlib golden。
2. 对 WorldQuant 101 与 GTJA Alpha191 为每个因子建立版本化输入/输出样例、公式口径来源、滚动预热、NaN、横截面 ties、分类字段与派生数据要求。公式库的 coverage、数值语义、权利状态分别呈现。
3. 公式/核心性能集和全部 TA-Lib 重叠集都使用逐案例中位严格门禁。commit `8d23cea` 的 Linux 20 轮结果在公式/核心组有 66 个慢案例；全量 201 个同名入口、3 种规模有 252/603 个慢案例，虽然整体几何均值高于 1×，但不满足“所有因子和公式快于 TA-Lib”的要求。按内核族优化递推平滑、复合指标和小数组调用路径；每次改动保留数值 parity，并用同一 Linux 安装 wheel 门禁复测。完整逐项列表及其后候选方向见 [发布门禁慢案例报告](reports/talib-release-gate-slow-cases-2026-11-30.md)。

### P1：OpenAP 学术特征库适配

1. 固定 OpenAP release（官方代码页当前标记 v2.1.0）、数据 schema、数据源修订和日期范围，不以“永远最新”作为复现版本。
2. 为每个 predictor 暴露稳定 ID、定义页/论文引用、频率、可用起始日期、输入列、更新批次和数据许可元数据。
3. 提供通过官方上游 client 拉取或读取本地文件的适配器；不随 Finkit wheel/crate 内置 CRSP/Compustat 数据。
4. 需要从原始财务和交易数据重新形成信号的场景，走独立的有许可数据 adapter；支持 point-in-time 财报可用日、复权、退市证券及历史数据版本。

OpenAP 论文报告 319 个特征定义；当前数据发布以 release 为单位，可用信号数、组合收益及 schema 会随 release 改动。官方代码页当前列出的 v2.1.0 包含 CRSP CIZ 迁移。因此不能把论文数字直接当作任意当前 release 的列数保证。

### P2：AQR / Ken French / q-factor 数据模型快捷入口

1. 继续复用 `load_french_factor_data()`、`load_aqr_dataset()` 与 `fit_factor_exposures()` 的通用底座。
2. 按官方数据文件逐一建立 schema manifest 和 fixture，覆盖 BAB、HML Devil、QMJ、Value and Momentum Everywhere、Momentum index；不从表格列名猜测经济含义。
3. 将数据源原始列映射与 Finkit 的规范因子 ID 分开。市场、币种、月/日频、收益单位、样本期和 as-of/revision 均随数据一起返回。
4. 组合形成器作为独立研究模块实施，需要持证 CRSP/Compustat 等源数据、退市处理、账目披露时点和源论文的再平衡口径；仅有日 OHLCV 不足以严谨重建上述模型。

### P2b：JKP Global Factor Data

1. 已提供 `load_jkp_dataset()` 本地文件适配器，读取调用者下载的因子收益、排序组合、行业、stock-level 和 firm-characteristic 表，并附带来源、数据种类、revision/as-of 与许可元数据；尚无自动下载和在线目录。
2. 后续提供固定 revision 的数据目录发现，先接入上游公开发布的因子收益、排序组合和参考映射，不把上游持续扩展的目录误写成静态 153 项。
3. 将 stock-level characteristic 作为独立 WRDS/授权数据接口；不把它与可下载的组合收益混为一类，也不在默认安装时拉取。
4. Catalog/CLI/Python 返回许可证标签、来源版本和可商用状态；CC BY-NC 4.0 数据不随 Finkit wheel、crate 或容器镜像再分发。

### P3：其余固定经典目录

1. 将 French Data Library 可读的地区版 FF3/FF5、Momentum、研究组合及历史归档统一映射到有版本和单位的目录；避免把文件的每次更新混为同一个回测版本。
2. 为 OpenAP predictor、组合收益和复现出处提供完整稳定 ID；先覆盖公开发布的目录与测试资产，再按数据可得性实现重算公式。
3. 增加常见横截面特征组：动量与反转、价值、盈利质量、投资/资产增长、低风险/贝塔、流动性、发行与稀释、应计、季节性。每项都标注来源、可用字段、披露日处理和是否属于论文原始定义。
4. 所有商业风险模型仅提供用户自带数据连接和通用暴露拟合，不发布供应商模型系数、专有公式或历史数据。

## 3. 统一调用约定

保留各类已有计算接口，并增加统一的发现/元数据视图；发现接口只负责说明如何调用，不把不同计算对象强行变成一个返回值：

```python
import finkit as ta

ta.available_factor_libraries()  # alpha158, amihud, gtja_alpha191
ta.available_feature_sets()     # alpha158, alpha360
ta.available_factor_models()    # FF, Carhart, q, SY, FH
ta.factor_model_catalog()       # 列顺序、来源、收益合同
ta.factor_library("gtja_alpha191").evaluate_panel(panel)
ta.factor_library("amihud").evaluate_panel("ILLIQ_21D", timestamps, symbols, fields)
ta.feature_set("alpha360").evaluate(...)
ta.openap_source(revision="<固定 release 或 revision>").catalog()
```

后续统一 catalog 的每一项至少含：`id`、`family`、`kind`（公式/特征矩阵/上游数据/组合收益模型）、来源版本、可调用 API、输入轴和字段、频率、列序、预热规则、许可/分发状态、参考样例及性能基线。`availability` 分为可直接计算、缺少行情字段、需要横截面、需外部数据集、需要商业/用户许可数据；批量执行不得静默丢弃不可计算项目。

## 4. 不纳入“全部”承诺的边界

- 文献中的 anomaly/factor zoo 持续扩张、定义互相重叠，很多论文没有固定可重算的机器可读公式或数据，不能承诺穷尽全部研究因子。
- Barra/MSCI、Bloomberg、FactSet、WorldQuant BRAIN 等专有定义/数据只接入用户已有且有权使用的 API 或本地数据，不复制其模型内容或发行数据。
- OpenAP、AQR、Ken French 等数据不断更新。适配器负责版本、schema、单位和来源审计；不把当前下载结果固化成跨版本恒定的数学语义。
- “实现了计算公式”不代表重建论文组合收益、复制历史收益结论、验证可交易性或能保证未来收益。

## 5. 建议里程碑

| 阶段 | 交付 | 验收 |
|---|---|---|
| C0 | 当前因子库、特征集、模型与数据适配器统一 inventory | 所有公开 ID 与实际 API 对得上；记录源版本、许可状态、所需输入轴 |
| C1 | Alpha158/360、GTJA191 语义与固定样例；WQ101 授权审查 | 逐列/逐因子覆盖，NaN 掩码、warm-up、ties、分类、无未来数据验证；授权未完成时不发布 WQ101 公式 |
| C2 | TA-Lib 性能收敛 | 公式/核心 160 项 × 20 轮逐案例中位严格快于 TA-Lib且 parity/API 零失败；全量 603 项逐项发布性能画像。ULTOSC@1M 当前尚未达标，需继续跟踪，不以整体几何平均宣称全项达标 |
| C3 | OpenAP release/schema 适配 | 固定 revision 可重复读取；变更显式提示；公开 ID 完整可发现，原始数据按来源许可管理 |
| C4 | French、AQR 与经典组合收益模型快捷入口 | 公开官方文件按 schema 加载；时间、地区、单位和缺失对齐可验证；OLS 与来源样例一致；可用输入明确区分于完整组合重建 |
| C4b | 经典特征和 anomaly catalog | 以有出处和可复现的 OpenAP/论文清单为上限，稳定 ID、字段依赖、发布日期/避免前视偏差规则齐备；商业库仅允许用户自有授权连接 |
| C5 | 授权/发布审查与版本发布 | 发行物内 catalog、公告、许可证及可运行示例与实际包一致；发布工作流通过 |

## 6. 参考资料

- Qlib Alpha158/Alpha360 与其当前源仓库、许可证：[Microsoft Qlib](https://github.com/microsoft/qlib)、[LICENSE](https://github.com/microsoft/qlib/blob/main/LICENSE)。
- WorldQuant/Kakushadze 101 的论文及权利说明：[arXiv:1601.00991](https://arxiv.org/abs/1601.00991)。本项目声明权利状态未确认，不将来源标注等同授权。
- GTJA Alpha191 来源及当前项目实现边界：[GTJA Alpha191 文档](gtja-alpha191.md)、[项目声明](NOTICE-GTJA-ALPHA191.md)。
- OpenAP 官方数据与发布说明：[Open Source Asset Pricing](https://www.openassetpricing.com/)、[官方代码/版本页](https://www.openassetpricing.com/code/)、[Federal Reserve 论文与数据材料](https://www.federalreserve.gov/econres/feds/open-source-cross-sectional-asset-pricing.htm)。
- Fama–French 官方数据与定义：[Data Library](https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html)、[因子构造说明](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library/f-f_factors.html)。
- AQR 官方可下载数据目录：[AQR Data Sets](https://www.aqr.com/insights/datasets)、[数据集使用与引用说明](https://www.aqr.com/insights/datasets/about-the-aqr-data-library)。
- AQR BAB 与 Value and Momentum Everywhere 官方数据集：[BAB Equity Factors](https://www.aqr.com/insights/datasets/betting-against-beta-equity-factors-daily)、[VME Monthly Factors](https://www.aqr.com/insights/datasets/value-and-momentum-everywhere-factors-monthly)。
- OpenAP 的公开 predictor、组合收益和复现数据入口：[Open Source Asset Pricing](https://www.openassetpricing.com/)。
- Jensen–Kelly–Pedersen 的全球因子目录、数据下载与许可证：[Global Factor Data](https://jkpfactors.com/)、[数据下载页](https://jkpfactors.com/data)、[上游数据说明](https://github.com/bkelly-lab/jkp-data)。论文目录覆盖 153 个因子、13 个主题和 93 个国家；上游仍在更新，数据许可与代码许可不同。
- Hou–Xue–Zhang 官方研究和数据：[Global-q](https://global-q.org/)。
