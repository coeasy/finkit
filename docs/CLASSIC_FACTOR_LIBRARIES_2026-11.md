# 经典因子库接入范围与实施路线（2026-11）

本文回答“还能接入哪些经典因子库，以及能否统一让用户调用”。结论是：**可以把主要公开研究库接入 Finkit，但不能把所有因子文献视为一份有边界的公式清单**。实现前需区分逐证券公式、特征集、学术信号/数据集、组合收益因子模型；它们的数据、计算轴、时间频率和许可条件不同。

**2026-12-04 最新完整 Linux 门禁（CVI 阈值更新后）：**201 个同名 API × 1K/100K/1M 共 603 项，20 轮中位数有 125 项慢于 TA-Lib（按长度 51/30/44）；核心/代表公式另有 27/160 项慢。两组均 0 API 错误、0 parity 失败，几何平均 speedup 分别为 1.500838× 与 1.314865×。逐项严格发布门仍未通过，不能据此发布。当前全量报告见[最新门禁](reports/talib-cvi-threshold-current-full-gate-20-linux-wsl-2026-12-04.md)；较早的 12-03 门禁与线性回归斜率、Donchian 优化报告保留为历史快照。

## 1. 当前代码覆盖

| 家族 | 典型内容 | 当前接入状态 | 仍需完成 |
|---|---|---|---|
| 技术指标算子 | TA-Lib 重叠的 Rust/Python 公共 API、核心公式 | 当前 Linux wheel 的 20 轮门禁覆盖 603 个公共案例及 160 个核心/代表公式案例，分别有 125 和 27 个中位数慢于 TA-Lib；两组均 0 API 错误、0 parity 失败 | 逐项严格发布门仍未通过，不能发布。详见[当前 Linux 门禁报告](reports/talib-cvi-threshold-current-full-gate-20-linux-wsl-2026-12-04.md)。Alpha 特征集和复合因子没有整库同构 TA-Lib 对手项，应使用独立数值金标与固定面板吞吐门禁。 |
| Qlib 特征集 | Alpha158、Alpha360 | Rust、Python、CLI 矩阵 API 已接入，列顺序固定；Alpha158 有 Qlib 逐列对照；Alpha360 固定提交 5435523 的 61×360 参考夹具逐格验证 | 保持上游版本、列定义及数值金标；许可记录以 Qlib 当前 MIT LICENSE 为准 |
| 经典价格信号 | Jegadeesh 短期反转、Jegadeesh–Titman 动量、George–Hwang 52 周高点 | 新增 `classic_momentum` 日频面板目录，含 3/6/9/12-1 动量、1 个月反转和 52 周高点特征 | 输入应为日频、拆分/分红调整后的 close/high；21/252 交易日是 Finkit 的明确近似口径；只计算个股特征，不声称复制论文的分组、组合权重、持有期或收益结果 |
| 基本面异常 | Sloan 应计、Novy–Marx 毛利率/资产、Cooper–Gulen–Schill 资产增长、Pontiff–Woodgate 股票发行、Piotroski F-score | `classic_fundamental` 面板目录提供 `ACCRUALS_ROA`、`GROSS_PROFITABILITY`、`ASSET_GROWTH`、`SHARE_ISSUANCE_1Y` 和九项信号加总的 `F_SCORE` | 调用方提供按信息公开日对齐的财报字段；prior 字段须为同口径上一财年值。F-score 的 13 个输入均须有效，否则输出 NaN；此处要求传入已按一致资产基数计算的 ROA/CFO-to-assets 等比率，不从财报原始记录重建论文样本或组合收益 |
| 经典价值特征 | Fama–French book-to-market 以及 earnings-, cash-flow-, sales-to-price、dividend yield | 新增 `classic_value` 目录，提供 5 个点时面板比率 | 分子使用同一币种与滚动年度口径的调用方字段；分母为同日市场资本化；非正/缺失 market cap 由调用方标记为缺失。输出是单证券特征，不构建 HML 投资组合 |
| 流动性与买卖价差 | Amihud ILLIQ、Roll 隐含价差、Corwin–Schultz 高低价价差 | 新增 `classic_liquidity` 日频面板目录；Roll 有 O(n) 可移除协方差滚动路径 | Amihud 需要收益和美元成交额（或 close、volume）；Roll 输出价格单位；Corwin–Schultz 输出比例并对逐日两日估计做 21/252 日均值；均为日线代理，不代替逐笔成交价差 |
| 公式化价量 alpha | WorldQuant 101 / Kakushadze《101 Formulaic Alphas》 | 暂缓接入；当前源码、金标、运行时目录和发行包均不包含该公式集 | 再分发权利未确认；按维护者要求不公开公式内容。只有取得明确授权并完成审查后才重新评估 |
| 券商短周期价量 alpha | GTJA Alpha191（191/191 项实验目录） | 按 191 个编号建立目录与 Rust/Python 面板接口 | 逐项独立数值金标与语义歧义审计尚未完成；再分发权利未确认，见随包声明 |
| 学术横截面特征 | Open Source Asset Pricing / OpenAP：数据发布按 revision 固定；截至 2026-12，官方最新发布为 2026.10，含 209 个 predictor 与 113 个 placebo；2021.03 是对应原论文的旧快照 | Python 可选上游连接器已接入，可读 predictor、组合收益及目录 | 固定 release/schema，并为可获取的 predictor 建版本化 catalogue；需要从原始数据重算的特征仍依赖有权使用的 CRSP/Compustat 等点时数据。新版与论文版的计数、字段和信号版本不可混用 |
| 全球学术因子数据 | Jensen–Kelly–Pedersen (JKP) Global Factor Data：论文分析 153 个特征因子、13 个主题、93 个国家和 4 个地区；官方技术文档的完整特征构造集扩展至 406 项，网站标示数据更新至 2025-12 | Python `load_jkp_dataset()` 可读取调用者下载的因子收益、组合收益、行业和 WRDS 派生表，并附带种类、版本、来源与许可元数据 | 仅本地读取，不下载或打包上游数据；公共预计算组合标记 CC BY-NC 4.0，WRDS 派生数据仍受用户数据源条款限制；在线目录发现和组合重建尚未实现 |
| 组合收益因子模型 | Fama–French 3/5/6、Carhart 4、Hou–Xue–Zhang q4/q5、Liu–Stambaugh–Yuan CH3/CH4、Pástor–Stambaugh 非交易/交易流动性 4 因子、Stambaugh–Yuan 4、Fung–Hsieh 7 | 规范因子列目录、通用 OLS 暴露拟合已接入；本地读取器包括 French、AQR、JKP、Pástor–Stambaugh 与 HXZ q/q5 因子收益；CH3/CH4 已加入模型目录和暴露拟合 | 官方文件版本、日历对齐及模型形成/组合构造仍需逐数据集契约；暴露 API 只拟合调用者提供的对齐收益序列 |
| AQR 因子数据 | BAB、HML Devil、QMJ 组合、Value and Momentum Everywhere、TSMOM、Momentum Indices、Century of Factor Premia、Commodities for the Long Run | `load_aqr_factor_data()` 已注册 10 个官方数据集 ID，要求调用方指定 vintage、frequency 和 source_units；旧通用读取器兼容保留 | 仍需对每个官方源文件补 schema fixtures、列语义及市场频率验收；不下载或重建上游数据 |
| 机器学习资产定价框架 | Gu–Kelly–Xiu（GKX）：股票特征与宏观变量驱动的横截面收益预测 | 作为单独的 `factor_model` / 预测模块，复用特征面板和滚动样本外评估，不注册成固定公式库 | 论文使用 94 个公司特征、宏观预测变量和行业指示；精确复现依赖点时 CRSP/Compustat 等数据、训练窗口、预处理及无前视验证。该框架是建模方法，不是可单独复制的因子目录 |
| Amihud 与 Pástor–Stambaugh 流动性 | Amihud 个股非流动性；Pástor–Stambaugh 聚合流动性水平、非交易创新和交易型 LIQ_V | Amihud `factor_library("amihud")` 已实现；`load_pastor_stambaugh_dataset()` 可读用户下载的作者数据，`factor_model("ps4")` / `factor_model("ps4_traded")` 可拟合两种流动性口径 | Amihud 的 21/252 日滚动窗是 Finkit 定义。Pástor–Stambaugh 文件按上游语义解析，`-99` 仅在交易型 LIQ_V 列映射为缺失；组合收益、市场和月份需由调用方对齐。 |

`F_SCORE` 需要 `ROA`、`PRIOR_ROA`、`CFO_TO_ASSETS`、`LEVERAGE`、`PRIOR_LEVERAGE`、`CURRENT_RATIO`、`PRIOR_CURRENT_RATIO`、`SHARES_OUTSTANDING`、`PRIOR_SHARES_OUTSTANDING`、`GROSS_MARGIN`、`PRIOR_GROSS_MARGIN`、`ASSET_TURNOVER`、`PRIOR_ASSET_TURNOVER`。这些当前/前期字段必须按财报公开日对齐；比率的资产分母和会计期间由调用方固定。13 个输入都必须有限，NaN 或无穷值会让该期 F-score 返回 NaN。

## 经典因子库完整接入目录（2026-12 快照）

潜在因子估计器也已加入可调用 API：Rust/Python 提供 Connor–Korajczyk
风格 APT 主成分拟合和 Kelly–Pruitt–Su IPCA。它们属于因子模型估计器，
不是逐证券公式因子；固定论文样本与大规模样本外验收仍在补齐。

“全部接入”按本目录登记的、来源固定且可以定义验收样例的公开研究库解释；不能承诺穷尽未来新增或所有已发表论文。对每个目录项，`factor_catalog()` 统一发现入口，但调用对象保留为单证券特征、时间序列信号、横截面因子、因子收益数据或风险模型，不将不同计算语义混成一种 API。

| 目录包 | 代表内容 | 当前 Finkit 接入形态 | 完成“可发布”还要做什么 |
|---|---|---|---|
| Qlib 特征集 | Alpha158、Alpha360 | Rust/Python/CLI `feature_set`；Alpha158 与 Alpha360 有固定列序和 Qlib 数值参考 | 发布包许可清单、跨平台同一夹具回归及上游 revision 记录 |
| 公式化证券 Alpha | GTJA Alpha191 | 191 个编号实验目录；Rust/Python 面板 API | 每条公式的独立语义/数值裁决、输入字段契约和来源权利审查；任一争议项必须显式标记，声明不能替代授权 |
| WorldQuant 101 | 论文中的专有 101 公式 | 当前从源码目录、金标、catalog 和发行物排除 | 不把免责声明或“侵权即删”当许可；只有取得明确的公式/代码再分发授权后才进入发布计划，调用方自有公式可通过通用面板表达式 API 计算 |
| 经典横截面异常库 | OpenAP / OSAP；Hou–Xue–Zhang (HXZ) 452 anomaly catalog；JKP 153 个论文因子及当前 themes 特征集；中国 A 股 anomaly catalog / Global-q China | OpenAP、HXZ、JKP、China Global-q 有 Python 本地数据连接器和来源元数据；一般特征公式由内置目录按可用字段计算 | 为每个 source release 固定 ID/schema/licence；区分“读取作者发布的组合收益”与“由证券/财务原始数据独立重算公式/组合”。JKP 当前 themes 与 2023 论文版计数不能混用；中国 426/469/452 等论文或发布计数须绑定具体 vintage |
| 美国/国际公开组合目录 | Ken French Data Library：FF3/5、动量、短/长期反转、地理市场因子、6/25/32/100 组合与断点 | `load_french_factor_data()` 本地文件连接器；FF3/5/6 factor model 已注册 | 按具体文件系列提供 schema fixtures、频率/单位/日历校验和 revision/as-of；自 2025-01 起美国研究收益采用 CRSP CIZ，旧结果需固定历史档案 |
| 研究组合与跨资产目录 | AQR BAB、QMJ、HML Devil、Value and Momentum Everywhere、Time-Series Momentum、跨资产百年因子溢价、商品长期指数 | `load_aqr_factor_data()` 提供 10 个具名数据集 ID，区分 BAB 日/月、QMJ 日/月、HML Devil 日、VME 月、TSMOM 月、Momentum Indices 月、Century of Factor Premia 月和 Commodities for the Long Run 月；旧 `load_aqr_dataset()` 通用读取器继续可用 | 调用者显式固定 vintage、频率与源单位；当前不推断列结构、不下载或重建组合。AQR 发布的是论文研究/假设组合序列而非实盘基金收益；Momentum Indices 另带 AQR/S&P 权利状态。各文件仍需补 schema fixture 和版本验收 |
| 已发表因子收益模型 | FF3/5/6、Carhart4、q4/q5、CH3/CH4、Pastor–Stambaugh、Stambaugh–Yuan、Fung–Hsieh7 | `factor_model()` 目录及 OLS 暴露拟合；French、HXZ、China Global-q、Pástor–Stambaugh 本地适配器 | 逐模型核验因子列、超额收益口径、缺失值、月份/交易日对齐；模型已注册不代表组合能从原始数据重建 |
| 经典个股信号 | 动量/反转、52 周高点、价值、盈利能力、应计、资产增长、股票发行、F-score、低波动、市场 beta、流动性价差 | `classic_momentum`、`classic_value`、`classic_fundamental`、`classic_risk`、`classic_liquidity` 和 Amihud 面板目录 | 逐条锁定论文窗口/调整数据/财报公开日；需要点时基本面和退市数据的特征必须拒绝未来数据，模型组合构造单独验收 |
| 宏观/固定收益/期权 | Welch–Goyal 市场收益预测变量、term/default spread、Cochrane–Piazzesi、Ludvigson–Ng、ACM；VRP、风险中性偏度/峰度 | Welch–Goyal、fixed-income、options 的本地 caller-data adapters | 明确 publication vintage、频率、单位和曲面/期限估计惯例；这些是预测变量或数据适配器，不是内置证券横截面因子 |
| 商业风险模型 | MSCI Barra、Bloomberg、FactSet、商业供应商模型 | 仅保留通用用户数据 adapter / 暴露拟合 | 不复制或重新发行专有公式、系数、风险矩阵或数据；只有用户有权取得的数据可接入 |

来源快照需跟随上游变化：OpenAP 官方页面记录 2026-10 数据迁移到 CRSP CIZ 与 Hugging Face；JKP 的作者数据页区分 153 个论文因子、可下载组合与 WRDS 个股特征，当前代码仓库又扩充 themes 目录；Ken French 页面列有多市场、多频率和历史组合归档；AQR 页面持续更新每日/每月的不同研究组合。因而新连接器必须 pin release/date、原始文件摘要和 schema，不能将单次通用文件读取冒称“整套库已完整复现”。

具体链接：[OpenAP 官方更新](https://www.openassetpricing.com/)、[JKP 数据下载](https://jkpfactors.com/data)、[JKP 官方数据代码/版本说明](https://github.com/bkelly-lab/jkp-data)、[Ken French Data Library](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html)、[AQR Data Sets](https://www.aqr.com/Insights/Datasets)、[Global-q](https://global-q.org/)、[中国 A 股异象研究](https://cfrc.pbcsf.tsinghua.edu.cn/__local/1/28/BE/ECB6EDE9DA787BEA738415A420D_9BF29B07_1BA025.pdf?e=.pdf)。

因此，可对**此处冻结版本的公开目录**逐项完成接入和验收；数据或权利受限的项目可交付 schema、调用接口及用户本地文件适配，但不能打包上游数据或声称独立重建。新增目录按“来源/许可 → 数据契约 → 参考样例 → 计算/连接器 → 性能和数值门 → catalog/文档 → 发行审查”逐包关闭。

> `Alpha101` 通常指《101 Formulaic Alphas》/WorldQuant 101 这一套，不应作为另一套 101 条内容重复注册。Qlib Alpha158 与 Alpha360 是特征集合；OpenAP 是可更新的研究数据集；Fama–French、AQR、q-factor 等主要是组合因子收益或暴露模型。它们都能有统一发现入口，但不能强行塞进同一种执行语义。

## 可纳入的经典家族清单

“全部”限定为项目锁定来源、版本、输入契约和验收样例的 catalog；学术 factor zoo 会持续增加、复用和修订，不能宣称穷尽所有论文。后续建议按以下目录逐批实现：

这意味着可以做到**将选定的经典公开库完整接入并提供统一发现/调用入口**；不能诚实承诺“把世界上所有因子论文全部实现”。例如，Ken French 数据库同时发布因子序列和多种按规模、账面市值比、盈利能力、投资分组的组合；AQR 与 JKP 提供按论文定义整理的跨市场组合因子；OpenAP 提供可更新的学术信号和测试资产。这些都可纳入固定 schema 的数据源适配，但“读取论文数据”不等于从原始证券与财务数据独立重建组合。优先将有固定 ID、正式来源和可验证样例的整套目录做完，再让用户通过自定义 catalog 接入其有权使用的研究集。

| 优先级 | 家族 / 代表信号 | Finkit 中适合的接口 | 主要依赖与边界 |
|---|---|---|---|
| 已接入 / 权利待核验 | Qlib Alpha158、Alpha360、GTJA Alpha191、经典动量/反转、经典基本面、经典价值、经典流动性 | `feature_set(...)` / `factor_library(...).evaluate_panel(...)` / `factor_catalog()` | Alpha360、GTJA191 仍按各自来源和权利状态逐项核验；WorldQuant 101 公式集暂不公开，见 [权利状态说明](NOTICE-WQ101.md) |
| 已有底座，按数据集扩充 | OpenAP/OSAP 固定 revision（优先 2026.10；另保留 2021.03 论文快照）、Ken French 市场/规模/价值/盈利/投资/动量及 6/25/32 组合 | 固定版本的 source connector 与规范数据表 | OpenAP 2026.10 的数据许可为 CC BY 4.0；公开文件可读取；要重算信号和组合形成仍需有权使用的历史证券、会计和退市数据 |
| 已接入版本化本地连接器 | 固定收益：Fama–French term/default spreads、Cochrane–Piazzesi、Ludvigson–Ng、Adrian–Crump–Moench | Python `load_fixed_income_factor_data(path, factor_family=..., vintage=..., frequency=...)` 与 `factor_catalog()` | 保留原始单位和用户给定修订号；这是已发布序列/预测变量读取，不独立估计期限溢价或重建债券组合 |
| 已接入方法元数据连接器 | 期权隐含：Variance Risk Premium、风险中性偏度/峰度、期权收益 | Python `load_option_factor_data(path, factor_kind=..., revision=..., maturity_rule=...)` 与 `factor_catalog()` | 隐含矩需要明确波动率曲面口径；VRP 还要求实现方差方法。连接器记录这些选择，不下载期权数据、不构建曲面或估计因子 |
| 已接入命名目录，待 schema 金标 | AQR BAB/QMJ/HML Devil/VME/TSMOM、Momentum Indices、Century of Factor Premia、Commodities for the Long Run | Python `load_aqr_factor_data(path, dataset_id=..., vintage=..., frequency=..., source_units=...)` 与 `factor_catalog()`；通用 `load_aqr_dataset()` 兼容保留 | 每套市场、频率、列定义、修订时间和使用条款仍需对照调用者合法取得的源文件核验；Momentum Indices 文件须遵从 AQR/S&P 权利条件；不把读取器冒称组合公式重建 |
| 已接入本地文件适配，后续补在线发现 | JKP Global Factor Data：论文目录 153 个特征、13 个主题、93 个国家/4 个地区，并记录当前上游扩充项 | `load_jkp_dataset(path, dataset_kind=..., revision=...)`；因子收益、排序组合、行业、stock-level 与 firm-characteristic 文件分开标记 | 数据页标注预计算数据 CC BY-NC 4.0，分析代码 MIT；stock-level 数据需 WRDS。适配器不下载/打包数据，在线目录和作品集重算仍待开发 |
| 分阶段实现 | Hou–Xue–Zhang《Replicating Anomalies》论文的 452 项异常变量、q/q5；Stambaugh–Yuan Mispricing；DGTW characteristic benchmarks；Green–Hand–Zhang / OpenAP predictor catalog；Gu–Kelly–Xiu 样本外预测框架 | 版本化论文目录/数据源适配器 + `factor_model`，与单证券特征和模型预测分层；OpenAP、JKP 与 HXZ 重叠信号用来源映射去重 | HXZ 数据库不能简单视为 452 个可直接执行的公式。需固定论文/数据发布版本、逐项字段和组合形成口径；完整重算依赖点时 CRSP/Compustat 等数据。GKX 还需完整样本外训练与模型指标复现 |
| 可纳入固定论文目录 | Sloan 应计；Novy-Marx 毛利率；Cooper–Gulen–Schill 资产增长；Piotroski F-score；52 周高点；行业动量；短期/长期反转；股票发行/稀释；特质波动率 | `factor_library()` 单证券特征或面板计算器，按输入字段和披露时间注明可用性 | 价格成交类大多可由 OHLCV 派生；会计类须用点时披露数据并处理重述、退市与复权。组合收益需单独实现排序、权重、再平衡和交易成本口径 |
| 多资产与横截面风险目录 | AQR BAB、QMJ、Value and Momentum Everywhere、时间序列动量/趋势、carry；Hou–Xue–Zhang Replicating Anomalies；OpenAP / Green–Hand–Zhang predictors | 有稳定来源版本的目录适配器、因子收益模型及通用暴露拟合 | 组合回报文件可适配读取；逐股票重建需要对应市场的价格、基本面、期货或利率数据。不能把官方已发布组合收益误标成 Finkit 从原始数据独立复现 |
| 流动性与微观结构 | Amihud ILLIQ、Pástor–Stambaugh 流动性风险、Roll spread、Corwin–Schultz spread、Kyle lambda、zero-trading / turnover | `liquidity` 家族的面板特征和组合模型 | Amihud、Roll、Corwin–Schultz 可用日线近似并明确估计口径；Kyle lambda、Pástor–Stambaugh 风险因子及更可信的价差/冲击估计需要逐笔成交、报价、市场聚合或额外回归输入 |
| 中国股票市场扩展 | GTJA Alpha191；Liu–Stambaugh–Yuan 中国 CH-3 / CH-4（CH-4 增加异常换手率因子）；Global-q 中国 A 股 469 项异象组合（动量、价值/成长、投资、盈利、无形资产、交易摩擦六类）；公开可核对的中证风格/行业因子序列；CNE5 等供应商风险模型只保留授权适配位 | GTJA 面板公式 API；CH-3/CH-4 的 `factor_model(...)` 列目录和 OLS 暴露拟合已接入；Python `load_china_global_q_dataset()` 可读取用户本地类别 ZIP/Excel 组合表 | CH-3/CH-4 的 A 股样本筛选、退市收益、因子组合构造及异常换手率窗口尚未由 Finkit 重建；Global-q 469 项数据是组合/回测参考，不等于 469 条可直接计算的信号公式；中国市场财务因子按报告可得日处理。供应商专有定义和系数仅通过用户授权适配，不重新发布 |
| 仅接用户自有授权数据 | Barra/MSCI、Bloomberg、FactSet、WorldQuant BRAIN 等商业库 | generic catalog/data adapter 或自定义 OLS | 不复制、重建或发行供应商专有定义、参数或历史数据 |

### 经典单因子与多资产目录补充

除了成套公式库和组合收益模型，还应将下列常被独立复现的论文信号编成版本化目录。它们可以统一从 `factor_library(id)` 发现和调用，但实现不能只按名称对号入座：需把论文口径、数据字段、可用时点、构造周期和输出对象一起纳入 ID 元数据。

| 类别 | 经典可复现项 | Finkit 目标接入形态 | 前置条件 / 当前边界 |
|---|---|---|---|
| 财务报表异常 | Sloan accruals、Novy–Marx gross profitability、资产增长/投资（Cooper–Gulen–Schill）、净股票发行/稀释、Piotroski F-score | `classic_fundamental` 点时面板特征；有足够字段时按论文口径生成横截面排序信号 | 需有权使用且保留历史版本的财务数据；按公开日期而不是报告期末避免未来函数；重述、退市和行业口径需有样例覆盖 |
| 盈利公告与反应 | 标准化意外盈利 SUE、公告后漂移 PEAD、分析师修正（仅在数据可用时） | 公告事件特征及事件时间轴 API，不伪装成普通日线 rolling 因子 | 需公告日期、历史预期/实际值及事件窗口；分析师数据通常涉及商业授权 |
| 风险、价值与季节性 | 市场 beta、特质波动率、低风险/低波、收益率或估值比、月度/日历季节性、行业动量 | 新增 `classic_risk` 日频目录，先覆盖 21/63/252 日样本波动率、252 日市场 beta 与 21 日最大日收益代理；后续逐步扩充特质波动率、日历季节性和行业动量 | 波动率以日收益为输入、使用样本标准差且不年化；MAX 用 21 个交易日近似上个自然月；市场 beta 需调用方提供同日、同市场的 market returns。它们是单证券特征，不重建论文组合 |
| 多资产横截面与时间序列 | AQR TSMOM / trend、carry、defensive、BAB、QMJ、VME；跨资产价值与动量 | 有来源版本的收益文件 adapter + 因子暴露拟合；另设用户数据驱动的策略构造器 | 官方研究数据多为作者发布的假设组合收益，并非实时产品收益；组合重建需要期货、利率、股指、汇率或基本面历史数据。AQR 明确指出各数据集口径和更新方式可能不同，必须固定文件与 revision |
| 其他公开 anomaly zoo | Green–Hand–Zhang/OpenAP、JKP、HXZ《Replicating Anomalies》452 项目录 | 统一映射源 ID、论文引用、数据发布版与可重建状态；相同定义跨库做 provenance 映射 | 452/153/319 等文献或数据发布计数不等于项目内置可执行公式数；字段、版本和点时数据不齐的项应标记 `data-required`，不得以下载收益表冒称独立公式实现 |
| 市场收益预测因子 | Welch–Goyal 股票市场溢价预测变量（经典月频 14 项及后续扩展版本） | 独立的 `market_predictor` 数据源/预测接口，保留原始变量 ID、频率、时间戳和数据 vintage | 这是预测总市场超额收益的时间序列宏观/估值变量，不是横截面个股因子；必须固定 Goyal 更新版或论文 vintage，避免将后续新增变量混称为原始 14 项 |
| 特征基准与主动管理归因 | Daniel–Grinblatt–Titman–Wermers（DGTW）125 格特征基准、Daniel–Moskowitz 动量组合 | 本地基准收益/组合分配读取器和主动收益归因 API；按持有期和年度重组键对齐 | DGTW 官方下载页明确要求合法 CRSP/Compustat 合并数据库订阅并要求引用；预计算基准适配不等于 Finkit 独立重建 |
| 经典实证测试资产 | Ken French 行业组合、规模与 beta/方差/残差方差/净股票发行等测试组合、国际和历史归档 | source manifest + CSV/TXT schema fixture，按国家、频率、分组、含息/不含息、发布版区分 ID | 文件更新会修订历史；组合收益是测试资产，不是单股因子公式。列目录应完整覆盖官方公开页面中所列的组合系列 |
| 跨资产因子与期货信号 | AQR 时间序列动量、商品 carry/spot-return、VME、BAB/QMJ/HML Devil、货币/债券/股票期货系列 | 按数据集构建 schema 化本地读取器，支持收益、风险暴露和组合归因；对用户期货曲线另提供 carry/趋势计算 | 上游文件是论文中的假设组合序列，样本终点与更新版可能不同；期货连续合约、展期、利率和货币转换须由数据契约显式给定 |
| 固定收益与利率因子 | Fama–French term/default；Cochrane–Piazzesi 债券超额收益预测因子；Ludvigson–Ng 宏观债券风险溢价因子；Adrian–Crump–Moench（ACM）期限溢价 | 独立 `fixed_income_model` / `market_predictor` 目录；分别提供作者数据适配、用户本地收益/yield 输入与预测或期限溢价计算 | 这些项目混合了组合收益因子、预测变量和模型估计值，不能注册成同一种静态公式；需要国债收益率/远期利率、债券超额收益、点时宏观变量及清楚的估计窗口。官方估计数据读取不等于从原始债券数据重建 |
| 期权隐含风险因子 | Bollerslev–Tauchen–Zhou 方差风险溢价（VRP）、隐含偏度/峰度、期权回报因子 | 单独的 `option_factor` 目录，支持显式的期权链快照、波动率曲面和标的实现波动输入；固定论文版本与期限/虚实值筛选 | 日 OHLCV/VIX 单序列不足以重建多数期权信号；完整计算通常需要有授权的历史期权链、利率、分红和标的价格。方差风险溢价的定义、期限配对和波动率曲面估计必须逐版本锁定 |

**能否“全部接入”：**可以把这里枚举、版本锁定且具有清楚输入契约的公开研究目录做成完整、可发现、可调用的 catalog；有授权原始数据时，可继续提供论文级组合重建。不能承诺穷尽不断扩张的全部学术 factor zoo，也不能把受版权/合同保护的公式和数据复制进发行物。API 可以统一，执行对象应分成逐证券/面板特征、事件信号、上游数据集读取、组合收益模型和策略重建几个入口；每项均返回来源、版本、所需字段、频率、预热、缺失规则、授权/数据状态。

因此，可以把上表明确列出的开放研究库和公开数据适配逐项接入，并统一发现/调用方式；无法承诺把所有已发表因子一次性穷尽。对缺少许可数据或唯一公式来源的库，用户可通过通用接口提供其有权使用的数据，Finkit 负责稳定的字段契约、时间对齐和计算 API。

## 2. 优先补齐的经典家族

### P0：已有库的正确性、性能和发行收口

1. 对 Alpha158/360 固定上游版本、列序、NaN/预热及 Qlib golden。
2. 对 GTJA Alpha191 条目建立版本化输入/输出样例、公式口径来源、滚动预热、NaN、横截面 ties、分类字段与派生数据要求。WorldQuant 101 暂停公开实现和公式文本；取得明确授权后再立项审查。
3. 公式/核心性能集和全部 TA-Lib 重叠集都使用逐案例中位严格门禁。AC 单项优化前最近一次 Linux 安装 wheel 20 轮全量结果：公式/核心组 47/160 项慢；全部 201 个同名入口、3 种规模有 194/603 项慢，按 1K/100K/1M 分别为 87/45/62，几何平均加速 1.3814×。两组均为 0 API 错误、0 parity 失败。默认 `AC(5,34,5)` 后续已用单项 20 轮门禁达到三种规模都快于 TA-Lib。AC 改动后的单轮全量诊断有 191/603 项慢（84/44/63），0 API/parity 错误；最慢项为 `SUPERTREND@1K`、`RMA@1K`、`SMI@1M`。该轮只用于分诊；正式 20 轮门禁待后续性能改动收敛再执行。逐案例数据见[此前 20 轮全量报告](reports/talib-current-candidate-multiround-20-2026-12-01.md)、[AC 单项报告](reports/talib-ac-optimization-2026-12-01.md)和[AC 后诊断报告](reports/talib-after-ac-diagnostic-2026-12-01.md)。
4. 将 Linux x86_64 向量数学扩展到 ACOS/ASIN/ATAN/COS/COSH/EXP/LN/LOG10/SIN/SINH/TAN/TANH；36 个函数/长度组合完成 20 轮复测，全部快于 TA-Lib，几何平均 3.7490×，parity/API 错误为 0，结果见[聚焦性能报告](reports/talib-math-transform-libmvec-2026-11-30.md)。这只是 12 个数学算子的聚焦结果，不代表全量门禁通过，也不代表其他平台达到同等速度。
5. 加入 RMA/ATR FMA 与 MACD 输出直写后，AC 单项优化前的候选全量 20 轮为 194/603 项中位数慢，按长度 87/45/62，几何平均加速 1.3814×；公式/核心 20 轮另有 47/160 项慢。该全量结果不代表之后的 AC 单项改动；详见[此前全量报告](reports/talib-current-candidate-multiround-20-2026-12-01.md)、[数学变换优化报告](reports/talib-math-transform-libmvec-2026-11-30.md)、[RMA FMA 复测](reports/talib-rma-fma-2026-11-30.md)和[ATR FMA 复测](reports/talib-atr-fma-2026-11-30.md)。MACD 直写优化在配对 20 轮的 1K/100K/1M 规模分别降低 4.7%/4.7%/35.8% 延迟，但 MACD 仍未快于 TA-Lib。
6. AC 融合内核用中间价环缓存滚动窗口的离场值，并对默认 5/34/5 参数做常量专用路径。Linux x86_64 安装 wheel 的 20 轮交替配对中，AC 在 1K/100K/1M 上比上一版分别快 30.8%/41.4%/36.4%，并比 TA-Lib 快 1.074×/1.556×/1.274×；三种规模均 20/20 轮更快，0 API 错误、0 parity 失败。非默认周期保留通用路径。Rust 聚焦单元测试通过；完整 TA-Lib 门禁与回归仍待重跑，当前不据单项结果发布。详见[AC 优化实测](reports/talib-ac-optimization-2026-12-01.md)。
7. AC 后一轮 603 项分诊结果中，最慢项依次包括 `SUPERTREND@1K` 0.486×、`RMA@1K` 0.496×、`SMI@1M` 0.496×、`SMI@1K` 0.511×、`MACDFIX@1M` 0.517×、`MINMAX@1M` 0.530×。这些是单轮优先级信号，不是最终中位性能；逐项复测应优先针对这些热点，完整 20 轮门禁仍是发布条件。详见[AC 后单轮诊断](reports/talib-after-ac-diagnostic-2026-12-01.md)。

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

1. 将 French Data Library 可读的地区版 FF3/FF5、Momentum、行业、beta/方差/净发行研究组合及历史归档统一映射到有版本和单位的目录；避免把文件的每次更新混为同一个回测版本。
2. 为 OpenAP predictor、McLean–Pontiff 97 项、Green–Hand–Zhang、HXZ/JKP 重叠目录建立来源 ID 对照表；重复信号共享 provenance，但保留定义、样本和发布版本差异。
3. 接入 Welch–Goyal 市场溢价预测数据并另设时间序列预测 API；区分论文原始 14 项月频变量与后续更新/扩展变量，不混入横截面股票因子 catalogue。
4. 按 DGTW 许可条件实现用户本地数据适配、特征基准对齐和主动收益归因；再增加 Daniel–Moskowitz 动量测试组合适配。
5. 增加常见横截面特征组：动量与反转、价值、盈利质量、投资/资产增长、低风险/贝塔、流动性、发行与稀释、应计、季节性；逐项记录来源、可用字段、披露日处理和论文原始定义。
6. 为 AQR 跨资产/商品/期货系列和固定收益经典目录建立独立 schema catalog；固定收益首批包括 FF term/default、Cochrane–Piazzesi、Ludvigson–Ng 与 ACM。先适配有版本的作者公开数据，再对用户有权使用的债券收益率、远期利率和宏观序列实现可复现计算；明确期限、样本、估计窗口、无风险利率和单位口径。
7. 所有商业风险模型仅提供用户自带数据连接和通用暴露拟合，不发布供应商模型系数、专有公式或历史数据。
8. 接入 VRP、风险中性偏度/峰度和期权收益因子作为独立数据目录；优先实现不携带第三方历史数据的计算器，并提供固定 option-chain schema、曲面构造规则、期限匹配和实现方差基准；没有期权链时清楚返回所需输入，不能以 VIX 单值冒充完整复现。
9. **已接入经典潜在因子估计器**：Connor–Korajczyk 风格 APT 主成分估计与 Kelly–Pruitt–Su IPCA 提供 Rust/Python API。APT 使用完整日期行并在小维度 Gram 矩阵上求解；IPCA 使用逐证券-日期缺失掩码、交替最小二乘和单位协方差归一化。合成低秩/条件因子面板恢复、缺失值和输入合同已覆盖。固定论文样本数值比对、因子数选择、大规模 T×N×K 基准和样本外估计仍需补充。参考：[Connor–Korajczyk (1986)](https://doi.org/10.1016/0304-405X(86)90027-9)、[Kelly–Pruitt–Su (2019)](https://doi.org/10.1016/j.jfineco.2019.05.001)。

## 3. 统一调用约定

保留各类已有计算接口，并增加统一的发现/元数据视图；发现接口只负责说明如何调用，不把不同计算对象强行变成一个返回值：

```python
import finkit as ta

ta.available_factor_libraries()  # alpha158, amihud, classic_fundamental, classic_liquidity, ...
ta.factor_catalog()              # features, formula libraries, models, data adapters
ta.available_feature_sets()     # alpha158, alpha360
ta.available_factor_models()    # FF, Carhart, q, SY, FH
ta.factor_model_catalog()       # 列顺序、来源、收益合同
ta.factor_library("gtja_alpha191").evaluate_panel(panel)
ta.factor_library("amihud").evaluate_panel("ILLIQ_21D", timestamps, symbols, fields)
ta.factor_library("classic_momentum").evaluate_panel_all(timestamps, symbols, daily_ohlc)
ta.factor_library("classic_liquidity").evaluate_panel_all(timestamps, symbols, daily_ohlc)
ta.factor_library("classic_fundamental").evaluate_panel_all(timestamps, symbols, pit_financial_fields)
ta.feature_set("alpha360").evaluate(...)
ta.openap_source(revision="<固定 release 或 revision>").catalog()
liquidity = ta.load_pastor_stambaugh_dataset("liq_data_1962_2025.txt")
ps_fit = ta.factor_model("ps4").fit(asset_excess_returns, aligned_factor_returns)
q5 = ta.load_hxz_factor_data("q5_factors_monthly.csv", model="q5", revision="2025-02")
china = ta.load_china_global_q_dataset("momentum_monthly_2023.zip", category="momentum")
market_predictors = ta.load_goyal_welch_predictors("PredictorData.xlsx", vintage="<数据版本>")
dgtw = ta.load_dgtw_dataset("dgtw_returns.csv", dataset_kind="benchmark_returns")
```

`classic_liquidity` exposes `ILLIQ_21D` / `ILLIQ_252D`, `ROLL_SPREAD_21D` /
`ROLL_SPREAD_252D`, and `CS_SPREAD_21D` / `CS_SPREAD_252D`. Roll uses price
changes and reports spread in price units; the first output needs a full set
of lagged changes. Corwin–Schultz first computes the daily two-bar high-low
estimate, clips negative alpha to zero, then averages only complete 21- or
252-estimate windows. These are daily-bar estimates, not transaction-level
spreads or paper portfolio reconstructions. The Roll estimator follows
[Roll (1984)](https://doi.org/10.1111/j.1540-6261.1984.tb03897.x); the high-low
estimator follows
[Corwin and Schultz (2012)](https://doi.org/10.1111/j.1540-6261.2012.01729.x).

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
| C1 | Alpha158/360、GTJA191 语义与固定样例；WQ101 权利与来源审查 | 逐列/逐因子覆盖，NaN 掩码、warm-up、ties、分类、无未来数据验证；WQ101 的源码和发行范围须按实际权利状态管理 |
| C2 | TA-Lib 性能收敛 | r8 已完成公式/核心 160 点 × 20 轮、公开重叠 603 点 × 20 轮；逐项中位均严格快于 TA-Lib，两个门禁均为零 API/parity 错误、零慢项。公开几何平均 2.0362×、最低 1.0143×；核心最低 1.0136×。详见[r8 公开门禁](reports/talib-fresh-wheel-r8-public-paired-20-2026-12-02.md)和[核心门禁](reports/talib-fresh-wheel-r8-release-core-paired-20-2026-12-02.md)。 |
| C3 | OpenAP release/schema 适配 | 固定 revision 可重复读取；变更显式提示；公开 ID 完整可发现，原始数据按来源许可管理 |
| C4 | French、AQR 与经典组合收益模型快捷入口 | 公开官方文件按 schema 加载；时间、地区、单位和缺失对齐可验证；OLS 与来源样例一致；可用输入明确区分于完整组合重建 |
| C4b | 经典特征和 anomaly catalog | 以有出处和可复现的 OpenAP/论文清单为上限，稳定 ID、字段依赖、发布日期/避免前视偏差规则齐备；商业库仅允许用户自有授权连接 |
| C5 | 授权/发布审查与版本发布 | 发行物内 catalog、公告、许可证及可运行示例与实际包一致；发布工作流通过 |

## 6. 参考资料

- Liu–Stambaugh–Yuan CH3/CH4 定义：[Size and Value in China](https://doi.org/10.1016/j.jfineco.2019.03.008)。Finkit 当前只提供规范模型列和暴露拟合，尚未独立重建作者组合。
- Welch–Goyal 市场收益预测变量由作者维护的历史数据页更新：[Amit Goyal Predictor Data](https://sites.google.com/view/agoyal145)；其月频预测变量是总市场溢价时间序列，不应与股票横截面 predictor zoo 合并。
- Daniel–Grinblatt–Titman–Wermers（DGTW）特征基准官方数据页提供 125 个基准组合、年度分组和历史组合分配，并要求 CRSP/Compustat 合法订阅和引用：[University of Maryland DGTW data](https://terpconnect.umd.edu/~wermers/ftpsite/Dgtw/coverpage.htm)。
- Ken French Data Library 还提供历史因子归档、国际市场、行业组合及 beta、方差、残差方差、净股票发行等研究组合：[官方数据目录](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html)。
- 经典股票风险/彩票特征包括 Ang, Hodrick, Xing, Zhang (2006) 的波动率研究与 Bali, Cakici, Whitelaw (2011) 的 MAX 特征。Finkit 的 `classic_risk` 实现以调用方日收益为输入的滚动样本波动率、市场 beta，以及按 21 个交易日近似的最大日收益；不重建论文中的横截面组合。[波动率论文](https://doi.org/10.1111/j.1540-6261.2006.00836.x) · [MAX 论文](https://doi.org/10.1016/j.jfineco.2010.08.014)。
- AQR 官方数据库覆盖跨资产时间序列动量、VME、QMJ、BAB 与商品研究数据；各文件按论文定义发布假设组合收益，部分更新版会重修历史数据，应固定 file revision：[AQR data library](https://www.aqr.com/Insights/Datasets) · [TSMOM monthly factors](https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Factors-Monthly) · [AQR 数据库说明](https://www.aqr.com/Insights/Datasets/About-the-AQR-Data-Library)。

- Qlib Alpha158/Alpha360 与其当前源仓库、许可证：[Microsoft Qlib](https://github.com/microsoft/qlib)、[LICENSE](https://github.com/microsoft/qlib/blob/main/LICENSE)。
- Piotroski, J. D. (2000), *Value Investing: The Use of Historical Financial Statement Information to Separate Winners from Losers*：九项基本面信号合成 F-score 的来源；本实现接受已按一致资产基数计算并按披露日对齐的当前/前期比率。[论文 PDF](https://www.ivey.uwo.ca/media/3775523/value_investing_the_use_of_historical_financial_statement_information.pdf)
- WorldQuant/Kakushadze 101 的论文及权利说明：[arXiv:1601.00991](https://arxiv.org/abs/1601.00991)。本项目声明权利状态未确认，不将来源标注等同授权。
- GTJA Alpha191 来源及当前项目实现边界：[GTJA Alpha191 文档](gtja-alpha191.md)、[项目声明](NOTICE-GTJA-ALPHA191.md)。
- OpenAP 官方数据与发布说明：[Open Source Asset Pricing](https://www.openassetpricing.com/)、[2026.10 官方数据集与版本目录](https://huggingface.co/datasets/OpenSourceAP/CrossSection)、[官方代码/版本页](https://www.openassetpricing.com/code/)、[Federal Reserve 论文与数据材料](https://www.federalreserve.gov/econres/feds/open-source-cross-sectional-asset-pricing.htm)。Federal Reserve 页面中的 319 个特征/205 个预测收益描述的是 2021 年论文数据快照；当前官方数据页列出 2026.10 revision（2026-10-28），其中 firm-level 文件含 209 个 predictor 与 113 个 placebo（且部分信号需 WRDS）。数据许可为 CC BY 4.0。目录实现必须把 release、文件 schema、信号方向、WRDS 依赖和许可一同锁定，不能混用不同 revision 的字段与金标。
- Fama–French 官方数据与定义：[Data Library](https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html)、[因子构造说明](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library/f-f_factors.html)。
- 固定收益扩展的代表来源：Fama–French（1993）[股票与债券共同风险因子说明](https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/Data_Library/f-f_factors.html)；Cochrane–Piazzesi（2005）[Bond Risk Premia](https://doi.org/10.1257/0002828053828581)；Ludvigson–Ng（2009）[论文与样例说明](https://www.nber.org/papers/w15188)及[作者维护的更新数据目录](https://sydney-ludvigson.squarespace.com/data-and-appendixes)；ACM 期限溢价[纽约联储数据页](https://www.newyorkfed.org/research/data_indicators/term-premia-tabs)。这些项目的输出对象不同，需分别固定来源数据、估计步骤与频率。
- 期权波动风险来源：Bollerslev–Tauchen–Zhou（2009）[Expected Stock Returns and Variance Risk Premia](https://doi.org/10.1093/rfs/hhp008)。VRP 典型做法比较期权隐含风险中性方差与实现方差；风险中性高阶矩依赖波动率曲面构造，因此目录需固定期权数据、曲面方法、到期日/行权价筛选和实现方差口径。
- AQR 官方数据目录：[AQR Data Sets](https://www.aqr.com/Insights/Datasets)、[数据集使用与引用说明](https://www.aqr.com/Insights/Datasets/About-the-AQR-Data-Library)。具名连接器链接：[BAB Daily](https://www.aqr.com/Insights/Datasets/Betting-Against-Beta-Equity-Factors-Daily)、[BAB Monthly](https://www.aqr.com/Insights/Datasets/Betting-Against-Beta-Equity-Factors-Monthly)、[QMJ Daily](https://www.aqr.com/Insights/Datasets/Quality-Minus-Junk-Factors-Daily)、[QMJ Monthly](https://www.aqr.com/Insights/Datasets/Quality-Minus-Junk-Factors-Monthly)、[HML Devil Daily](https://www.aqr.com/Insights/Datasets/The-Devil-in-HMLs-Details-Factors-Daily)、[VME Monthly](https://www.aqr.com/Insights/Datasets/Value-and-Momentum-Everywhere-Factors-Monthly)、[Time-Series Momentum Monthly](https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Factors-Monthly)、[Momentum Indices](https://www.aqr.com/Insights/Datasets/Momentum-Indices-Monthly)、[Century of Factor Premia](https://www.aqr.com/Insights/Datasets/Century-of-Factor-Premia-Monthly)、[Commodities for the Long Run](https://www.aqr.com/Insights/Datasets/Commodities-for-the-Long-Run-Index-Level-Data-Monthly)。
- OpenAP 的公开 predictor、组合收益和复现数据入口：[Open Source Asset Pricing](https://www.openassetpricing.com/)。
- Jensen–Kelly–Pedersen 的全球因子目录、数据下载与许可证：[Global Factor Data](https://jkpfactors.com/)、[数据下载页](https://jkpfactors.com/data)、[上游数据说明](https://github.com/bkelly-lab/jkp-data)。论文目录包含 153 个特征因子；完整构造文档扩展到 406 个特征，覆盖 13 个主题、93 个国家和 4 个地区。网站标示数据更新至 2025-12；数据许可与代码许可不同。
- Hou–Xue–Zhang 官方研究和数据：[Global-q](https://global-q.org/)。
- Hou, Xue, Zhang (2020), *Replicating Anomalies*：论文建立 452 项异常变量的数据目录；Global-q 提供 q/q5 因子与异常测试组合。官方因子文档写明收益以百分数 CSV 发布，页面列示更新至 2024-12；重算因子需要 CRSP/Compustat 点时数据。[期刊论文](https://doi.org/10.1093/rfs/hhy131) · [Global-q 数据库](https://global-q.org/) · [2025-02 因子技术文档](https://global-q.org/uploads/1/2/2/6/122679606/factorstd_2025feb.pdf)。452 项集合与 OpenAP/JKP 有重合，应通过来源 ID 对齐，不应把不同数据版本拼成一个无版本公式库。
- Green, Hand, Zhang (2017), *The Characteristics that Provide Independent Information about Average U.S. Monthly Stock Returns*：特征异象目录的代表性研究；与后续 OpenAP/JKP/HXZ 数据重叠项用来源映射去重。[期刊论文](https://doi.org/10.1016/j.jfineco.2017.01.001)。
- 多资产信号参考 AQR 官方数据目录及各 dataset 的论文链接；当前目录包含 BAB、QMJ、Value and Momentum Everywhere、Time-Series Momentum、carry/defensive 等不同来源与频率的数据。AQR 将其说明为论文描述的假设组合收益，且原始论文样本与滚动更新序列应分开固定版本。[AQR datasets](https://www.aqr.com/Insights/Datasets) · [AQR 数据集说明](https://www.aqr.com/Insights/Datasets/About-the-AQR-Data-Library)。
- Jensen, Kelly, Pedersen (2023), *Is There a Replication Crisis in Finance?*：论文考察 153 个特征因子；JKP 数据页列出 13 个主题、93 个国家及 4 个地区的因子/组合收益，配套技术文档则描述 406 个特征及对应构造。网站新闻标注数据已更新至 2025-12。实际接入需区分论文 153 因子清单与完整 406 特征构造集，并以选定 revision/schema 为准。[JKP 数据下载](https://jkpfactors.com/data) · [JKP 数据说明](https://data.jkpfactors.com/documents/Documentation.pdf)。
- Liu, Stambaugh, Yuan (2019), *Size and Value in China*：定义中国市场 CH-3 与加入换手率/流动性因子的 CH-4。[期刊论文](https://doi.org/10.1016/J.JFINECO.2019.03.008)。重建因子收益需独立核验 A 股样本筛选、退市收益及换手率计算口径。
- Li, Liu, Liu, Wei (2024), *Replicating and Digesting Anomalies in the Chinese A-share Market*：Global-q 数据库公开 469 项 A 股异象组合，按六类整理并提供构造技术文档；应作为独立中国市场目录和参考数据源接入，不能把组合回报文件误当作独立实现的公式。[论文/数据库介绍](https://www.gsm.pku.edu.cn/finvc/info/1036/1104.htm) · [异象组合和技术文档入口](https://www.gsm.pku.edu.cn/finvc/info/1028/1145.htm)。

## 2026-12-04 新增候选核验

本次补充检索后，建议把“全部接入”限定为冻结版本、来源和输入契约的目录，不重复建设同一研究库的别名，也不把论文中庞大的信号搜索空间当成现成、可逐项复现的公式包。

| 候选 | 目录定位 | 接入决定与验收边界 |
|---|---|---|
| Chen–Zimmermann Open Source Cross-Sectional Asset Pricing / OpenAP | 一个研究项目的论文/旧版快照、可更新数据发布及代码入口；不是两套独立因子库 | 现有 OpenAP 适配继续覆盖，按 release 保留来源 ID、字段 schema 和版本差异；不再重复登记“OSAP”公式。2021 论文统计、2021.03 旧快照与 2026.10 发布的目录数不可混作一个固定公式数 |
| Daniel–Hirshleifer–Sun（DHS）behavioral factor model | 三因子模型：市场因子、长周期融资/管理因子 FIN、短周期盈余公告漂移因子 PEAD | 已接入 `factor_model("dhs_bf3")`，可发现因子列并拟合 OLS 暴露；FIN/PEAD 组合构造仍须单独研究；需要点时财报/融资数据、盈余公告与惊喜值、精确再平衡和合法 CRSP/Compustat 数据。没有这些输入时只能加载作者/用户已有因子收益，不能声称从 OHLCV 完整重建 |
| Xiong、Tang、Cao、Zhang（2025）中国基本面信号库 | 论文报告逾 8,000 个候选基本面信号、142 项通过其筛选，并以 PCA 聚合构造一个扩展 FF3 的四因子模型 | 列为待 source package 核验的研究扩展，不直接宣称 8,000 项已可计算。先固定完整信号字典/表达式、原始字段、样本与筛选规则、可用数据和代码/数据授权；资料齐全后再按信号分层生成目录、golden 和 PCA 模型，不把论文摘要的结果当作本地实现验证 |
| Green–Hand–Zhang、McLean–Pontiff、Harvey–Liu–Zhu 等跨论文异常清单 | 文献目录与 predictor provenance 集合，和 OpenAP、HXZ、JKP 有大量重叠 | 继续使用来源前缀 ID 和论文定义交叉映射；仅对缺少可验证定义/字段/样例的条目补建，不按文献名称重复复制一份公式库 |

因此，项目可完整接入上述候选中具备来源、版本、输入、合法数据和参考样例的有限子集；缺少公式字典或可许可原始数据的项目保持显式 `source-required` / `data-required`，不能把“接口已注册”写成“论文完整复现”。OpenAP/OSAP 是一项已纳入的库；DHS 可作为新增的独立模型候选；2025 中国 8,000 信号库需先确认可复现材料再决定实现范围。

- Daniel, Hirshleifer, Sun (2020), *Short- and Long-Horizon Behavioral Factors*：[Review of Financial Studies 论文](https://doi.org/10.1093/rfs/hhz069)。论文将市场因子与 FIN、PEAD 合并为 behavioral factor model；二者分别对应长期融资/管理错价与短期 earnings-announcement drift。
- Xiong, Tang, Cao, Zhang (2025), *A New Four-factor Model for the Chinese Stock Market*：[期刊论文 PDF](https://down.aefweb.net/AefArticles/aef260212XiongTangCaoZhang.pdf)。论文摘要报告超过 8,000 个中国基本面候选信号及 142 个通过两项筛选的信号；此目录的可执行性、源数据条款和参考输出仍需独立核验。
