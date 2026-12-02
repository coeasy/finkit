# Signature-specialized Python dispatch wrappers (2026-12-01)

## Finding

For small arrays, the package-level generic `*args, **kwargs` exception-translation wrapper was a material part of public call latency. A raw-extension MEDPRICE call took about 0.49–0.54 µs in local paired microchecks, versus about 0.47–0.48 µs for TA-Lib; the generic public facade added roughly 0.2 µs. This identified a shared binding-layer cost in the 1K slow-case cluster.

## Change

The public facade now creates a wrapper with the native callable's declared signature at import time. It forwards bound arguments directly, translates native validation exceptions using the same message rules, and converts legacy numeric lists to NumPy results outside the exception-handling block. Callables without a usable signature retain the generic fallback. The change avoids constructing a variadic argument tuple and keyword dictionary for each normal call.

## Paired result

On Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib 0.8.1, 15 representative slow APIs were measured at 1K/100K/1M rows for 20 paired rounds (45 API/size cases). API errors: 0; parity failures: 0.

| Rows | Median latency reduction across APIs | APIs with lower candidate median | Cases winning at least 18/20 rounds |
|---:|---:|---:|---:|
| 1K | 8.38% | 15/15 | 14/15 |
| 100K | 1.42% | 13/15 | 0/15 |
| 1M | 0.06% | 8/15 | 0/15 |

The tested APIs remain slower than TA-Lib at 1K, so this is not a release-gate pass. A first trial used a generated source string that fell back to the generic wrapper; that run is excluded. The originally linked paired measurements used different native extension hashes and are therefore retained only as historical end-to-end observations. The **matched-binary** 20-round wrapper-only run now confirms a stable short-array reduction: 13.94% median across APIs at 1K, all 15/15 selected APIs lower, and all 15/15 winning at least 18/20 rounds. At 100K the median reduction is 1.28% (14/15 lower); at 1M it is 0.67% (8/15 lower), with no selected API still slower than TA-Lib at either large size. See the [matched-binary report](talib-signature-wrapper-matched-core-paired-20-2026-12-01.md) and [machine summary](talib-signature-wrapper-matched-core-paired-20-2026-12-01/summary.json). The current candidate's separate full public-overlap TA-Lib gate is available in [the full comparison report](talib-signature-wrapper-full-gate-paired-20-2026-12-01.md).
