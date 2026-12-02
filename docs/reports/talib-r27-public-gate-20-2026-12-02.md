# r27 TA-Lib 全量公开接口门禁

## 环境与覆盖

- Finkit 0.7.0 本地候选 wheel SHA-256：`53493DD8B01A1D59B570B3050F65A449D50EF974706DE6849777DDFC3E874B7C`
- Rust 扩展 SHA-256：`7C742A7752BF538B05D3A92580F85EA6C381957BCC0DD1520731569A682F9B16`
- Windows x64、Python 3.13.13、TA-Lib Python/C 0.8.1
- 201 个公开重叠 API × 1K/100K/1M × 20 轮，共 603 个逐项中位数
- 计时在单进程内交替执行 20 轮；每项先校验 API 调用及数值 parity

## 结果

| 指标 | 结果 |
| --- | ---: |
| API 错误 | 0 |
| 数值 parity 失败 | 0 |
| 中位速度比不高于 1.0 的项 | 48 / 603 |
| 1K 慢项 | 47 |
| 100K 慢项 | 0 |
| 1M 慢项 | 1 |
| 几何平均速度比 | 1.8355× |

1K 慢项：AD、AVGPRICE、BETA、MEDPRICE、MIDPOINT、MOM、OBV、RSI、TRANGE、VAR、WMA、VWAP、ADR、AO、CMOU、CVI、NVI、WAD、CMF、HA、BBANDS、LINEARREG_SLOPE、MAX、MIN、MINMAX、STOCHRSI、ULTOSC、ACOS、ASIN、ATAN、COS、COSH、EXP、LN、LOG10、SIN、SINH、TAN、ADD、MULT、SUB、CDL3INSIDE、CDL3OUTSIDE、CDLENGULFING、CDLEVENINGDOJISTAR、CDLHIKKAKE、CDLMATCHINGLOW、CDLSTICKSANDWICH、CDLTASUKIGAP。1M 慢项：ULTOSC。

相较 r24 同协议 56/603 慢项，r27 减少 8 项，几何平均由 1.8279× 升至 1.8355×。r27 将满足条件的 NumPy 直通 API 绑定为原生函数别名，减少短数组调用的 Python 包装开销；新增 Python 绑定全套测试后，兼容性门通过。

**严格逐项性能门仍未通过，不可据此发布。** 48 项慢项主要集中在 1K；几何平均不能抵消逐项落后。此报告覆盖 TA-Lib 同名公开 API，不代表 Alpha、WQ101、GTJA191 或其他因子库存在同构 TA-Lib 对照。所有逐项速度比、延迟和 parity 字段见[机器报告](talib-r27-public-gate-20-2026-12-02.json)。
