# Linux TA-Lib 安装 wheel 20 轮严格门禁（1498220）

- 候选提交：`1498220ef0253c971d49a08e4ec4756fe60eddce`
- GitHub Actions：[installed-wheel-gate #47269692609](https://github.com/coeasy/finkit/actions/runs/47269692609)
- 环境：Linux x86_64 / Python 3.12.16 / NumPy 2.3.3 / TA-Lib Python+C 0.8.1 / Finkit 0.7.0
- 测量：每案例 20 轮交替配对，以中位数逐项比较；速度比 = TA-Lib 延迟 ÷ Finkit 延迟；大于 1 表示 Finkit 更快。
- 结果：两个门均失败。公开重叠组 193/603 个案例慢于 TA-Lib，几何平均 1.398236×；核心/代表公式组 63/160 个案例慢，几何平均 1.1902×。两组均为 0 API 错误、0 数值或 NaN 掩码差异。
- 公开组慢项按规模：1K 84 项、100K 53 项、1M 56 项。核心/代表公式组：1K 21 项、10K 12 项、100K 15 项、1M 15 项。
- 几何平均快于 1 不满足逐项发布要求；每个慢项需单独优化并复核。

## 逐项明细

- [全部公开 TA-Lib 重叠慢项（193 项）](all-current-public-overlap.md)，机器摘要：[JSON](all-current-public-overlap.json)
- [核心/代表公式慢项（63 项）](release-formula-core.md)，机器摘要：[JSON](release-formula-core.json)
- [合并门禁机器摘要](summary.json)

## 优化顺序

1. 先处理公共滚动/递推内核及公式路径：PERCENTRANK、RVI、ATR/ATR14、OBV、TEMA、STD/STDDEV、KAMA、TRANGE、RMA、TRIX、MACD。
2. 并行处理可用算术融合的价格与成交量信号：WCLPRICE、MEDPRICE、WAD、BOP、AD/ADOSC；短数组优先检查绑定调用成本，长数组检查循环和 SIMD 访存。
3. 形态和多阶段指标按家族逐项剖析：SuperTrend、Heikin-Ashi、HMA、TRIMA、T3、CMF、PVO、TSI 以及出现慢项的蜡烛形态。已被配对数据否决的实现不重复采用。
4. 每个改动先做语义/NaN parity 与定向 40 轮配对；候选合并后重跑本报告的全部 763 项 Linux 20 轮门。只有慢项归零且 CI/跨平台检查全通过，才进入版本发布。

这些结果仅对应上述固定提交与 Linux runner。Windows/WSL 的快慢结论不能替代该门禁。