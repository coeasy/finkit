# Python Guide

Finkit Python uses PyO3 + maturin. Version `0.6.0` is distributed on PyPI as
`qx-finkit` and imports as `finkit`; it ships platform-specific CPython
stable-ABI wheels (`cp38-abi3`) validated across GIL-enabled CPython 3.8-3.14.

## Release status

`v0.6.0` is published on GitHub Releases. The verified wheel families are:

- Linux x86_64 — manylinux 2.17 / manylinux2014;
- Windows x86_64 — `win_amd64`;
- macOS x86_64;
- macOS arm64.

Not in the v0.6.0 wheel matrix: Linux arm64, musllinux, 32-bit Windows, PyPy, and free-threaded CPython.

The v0.6.0 Python distribution is published on PyPI as `qx-finkit`; its import
name remains `finkit`.

## Install a Release wheel

Install from PyPI:

```bash
python -m pip install --upgrade pip
python -m pip install qx-finkit==0.6.0
```

Verify outside the source tree:

```bash
cd /tmp  # use another clean directory on Windows
python - <<'PY'
import numpy as np
import finkit as ta

close = np.arange(1.0, 101.0, dtype=np.float64)
rsi = ta.rsi(close, timeperiod=14)
assert len(rsi) == 100
assert np.isfinite(rsi[-1])
print("Finkit OK", rsi[-1])
PY
```

## Qlib feature sets

The Python binding exposes Alpha158 and Alpha360 as time-by-feature NumPy
matrices. Alpha158 preserves Qlib's 158-column feature order; Alpha360 returns
the six 60-lag price/volume groups in Qlib order.

```python
import numpy as np
import finkit as ta

close = np.arange(1.0, 101.0, dtype=np.float64)
open_ = close - 0.2
high = close + 1.0
low = close - 1.0
vwap = close
volume = np.full(close.size, 1_000_000.0, dtype=np.float64)

features = ta.feature_set("alpha360").evaluate(
    open=open_, high=high, low=low, close=close, vwap=vwap, volume=volume,
)
assert features.shape == (len(close), 360)
```

Use `ta.feature_set("alpha158")` for the 158-column matrix or
`ta.factor_library("alpha158")` to access the existing named factor library.
The WorldQuant 101 formula set is excluded while redistribution rights remain
unconfirmed. Caller-owned formula libraries remain supported.

## Build from source

```bash
git clone https://github.com/coeasy/finkit.git
cd finkit
git checkout v0.6.0

python3 -m venv .venv
source .venv/bin/activate  # PowerShell: .\.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip
python -m pip install "maturin>=1.5,<2.0" "numpy>=1.24" pytest

cd ffi/python-binding
maturin develop --release
cd ../..
python -m pytest ffi/python-binding/tests -q
```

Source builds need Rust 1.85+ and the platform's native compiler/linker.

## Input contract

For best performance and predictable behavior:

```python
import numpy as np

close = np.ascontiguousarray(close, dtype=np.float64)
```

Use one-dimensional arrays. OHLCV arrays passed to one computation must have the same length. Rolling outputs preserve input length and normally start with warm-up `NaN` values.

## Indicator examples

```python
import numpy as np
import finkit as ta

close = np.arange(1.0, 101.0, dtype=np.float64)
high = close + 1.0
low = close - 1.0
open_ = close - 0.25
volume = np.full(close.size, 1_000_000.0)

sma20 = ta.sma(close, timeperiod=20)
ema20 = ta.ema(close, timeperiod=20)
rsi14 = ta.rsi(close, timeperiod=14)
macd, signal, hist = ta.macd(close, 12, 26, 9)
atr14 = ta.atr(high, low, close, timeperiod=14)
obv = ta.obv(close, volume)
```

The package wrapper converts public numeric native list/tuple results to NumPy arrays recursively.

## Chanlun structures and chart overlay

The Chanlun API keeps the structural stages explicit: inclusion-free bars,
fractals, strokes, segments, and centers. It uses zero-based bar indices so
the result can be joined back to a pandas index without imposing a timestamp
type on the native core.

```python
structures = ta.chan_analyze(
    open_, high, low, close, volume,
    min_stroke_bars=6,
    variant="standard",              # conservative / standard / aggressive
    stroke_policy="configurable",    # configurable / fixed5 / fixed6 / fixed7 / threshold
    center_policy="dynamic",         # three_stroke / dynamic / hierarchical
    min_stroke_change_ratio=0.01,
    signal_min_strength=0.2,
)
print(structures["strokes"])
print(structures["centers"])
print(structures["signals"])
```

多周期可以显式指定聚合因子，也可以让核心库根据数据长度自动选择：

```python
mtf = ta.chan_analyze_multi(
    open_, high, low, close, volume,
    factors=None,       # 自动选择；也可传 [1, 5, 20]
    auto_levels=3,
    min_frame_bars=20,
    variant="standard",
)
for frame in mtf["frames"]:
    print(frame["label"], frame["analysis"]["trend"])
```

时间戳数据可以按真实秒数聚合；不传 `durations_seconds` 时会按观测到的
基础周期自动选择层级，`origin_seconds` 可用于对齐交易所开盘边界：

```python
mtf = ta.chan_analyze_multi_timestamps(
    timestamps, open_, high, low, close, volume,
    durations_seconds=[5 * 60, 20 * 60],
    origin_seconds=session_open_unix,
)
print(mtf["resonance_direction"], mtf["resonance_score"])
```

对于真实市场时间轴，可使用内置市场 session 和时区适配器。支持
`a_share`、`china_futures`、`hong_kong`、`us_equity` 和 `crypto`；节假日、临时休市、半日市和具体期货品种 session 可由用户覆盖：

```python
mtf = ta.chan_analyze_multi_timestamps_calendar(
    timestamps, open_, high, low, close, volume,
    market="us_equity",
    durations_seconds=[30 * 60, 4 * 60 * 60],
    # IANA 常用名称；美股自动处理夏令时
    timezone="America/New_York",
    holidays=["2026-07-03"],
    # (open_seconds, close_seconds)，用于期货品种或半日市覆盖
    sessions=[(9 * 3600 + 30 * 60, 16 * 3600)],
    special_sessions=[
        ("2026-11-27", [(9 * 3600 + 30 * 60, 13 * 3600)]),
    ],
)
```

市场 preset 只提供稳定的常规 session 与时区；交易所每年发布的假日表、临时休市和品种差异应由数据接入层传入，避免把会变化的交易所公告固化在数值核心。

如果只需要查询某个时间戳属于哪个 session，可直接使用统一的市场日历解析器；
它与 Node/WASM 的市场、时区和覆盖参数保持一致；Python 返回字典使用下划线字段，
并额外保留解析后的 `market` 与 `timezone`：

```python
session = ta.resolve_market_session(
    "us_equity",
    timestamp,
    timezone="America/New_York",
    holidays=["2026-07-03"],
    # 期货品种、半日市和临时交易时段可覆盖 preset
    sessions=[(9 * 3600 + 30 * 60, 16 * 3600)],
)
if session is not None:
    print(session["session_day"], session["open_timestamp"], session["close_timestamp"])
```

需要保留交易所文件的 `source`/`revision` 时，使用上面的 JSON 或年度 CSV
解析器；直接 preset 解析器适合日常查询和轻量适配。

组合指标可以用声明式依赖图表达，计算结果按名称返回；同一中间结果只会在一次请求中计算一次：

```python
graph = ta.compute_composite(
    close=close,
    definitions=[
        ("fast", "ema", ["close"], [5]),
        ("slow", "ema", ["close"], [20]),
        ("spread", "sub", ["fast", "slow"], []),
        ("signal", "sma", ["spread"], [3]),
        ("cross", "cross_up", ["spread", "const:0"], []),
    ],
    outputs=["spread", "signal", "cross"],
)
```

`definitions` 的输入可以是 `close/high/low/volume` 等原始序列、其他定义名，
或 `const:<数字>`。内置函数覆盖常用均线、RSI、ATR、MACD、BOLL、VWMA、收益率、
Z-score、滚动统计、`threshold`/`between`/`clip` 阈值算子和交叉检测；Rust 层同时
提供注册自定义函数的扩展点。`evaluate_borrowed` 路径对原始序列采用零拷贝借用，
只有组合运算结果进入拥有内存，适合实时图表和批量策略计算。

To render the same structures on the main K-line panel:

```python
chart = ta.KlineChart(data, language="zh", title="缠论结构")
chart.add_chan(min_stroke_bars=6, show_labels=True)
# 大数据总览：只绘制最新窗口，并自动使用语义正确的 OHLCV 聚合
chart.set_viewport(end=2000, pixel_width=1600, overscan_bars=40, follow_latest=True)
chart.set_lod_policy("auto")
chart.set_layer_visible("volume", True)
svg = chart.to_svg_string()
```

数据接入层保留 `validate()` 的长度兼容检查，并额外提供
`validate_ohlcv()` 与 `validation_errors()`，可在进入指标、缠论和图表前检查
非有限值、OHLC 越界和负成交量。

HTML 输出支持类似通达信的鼠标浮动数据窗：在主图区域移动鼠标即可查看当前
K 线的 OHLC、涨跌、振幅、成交量、源数据区间以及命中的缠论对象；滚轮缩放、
拖动平移后数据窗会继续跟随当前显示位置。SVG 是静态输出，交互请使用
`to_html_string()` 或 `save_as_html()`。

对于超密集图表，可使用 `to_canvas_html()` 或 `save_as_canvas_html()` 输出
Canvas 2D 命令流 HTML。它只创建一个画布，仍保留 OHLCV、指标值、事件和缠论命中
浮窗，适合降低浏览器 DOM 压力；更复杂的自定义前端可继续消费
`to_json_string()` 的场景和数据载荷自行绘制。

数据窗还会显示当前可见的 MA/EMA、BOLL、MACD、RSI、KDJ、SAR 和自定义指标值。
自定义指标可直接从 Python 注册：

```python
chart.add_custom_indicator("我的信号线", signal_values.tolist())
chart.add_event_marker(120, "突破候选", value=float(highs[120]))
chart.set_chan_thresholds(0.001, 0.002, 0.1, 0.001)
chart.set_interaction(
    show_crosshair=True,
    show_data_window=True,
    enable_pan_zoom=True,
    enable_keyboard=True,
)
```

HTML 交互使用 Pointer Events，鼠标、触控板和触屏共用同一套缩放/平移路径；
左右方向键可在获得焦点的图表上逐根查看 K 线。若嵌入端需要完全静态的 HTML，
可使用 `chart.set_interaction(enabled=False)`。

实时行情可以直接使用 `upsert_kline()`：同一日期会修订当前 K 线，日期变化
则追加新 K 线；`append_kline()` 和修订接口会拒绝非法 OHLCV。研究回放可用
`set_replay_window()` 设置窗口和游标，再用 `replay_next()` 逐步推进，返回值
始终是源数据的半开区间 `[start, end)`。

高频接入可使用 `upsert_klines([(date, open, high, low, close, volume), ...])`，
一次校验并批量更新，导出图表时只重建一次。图表也支持
`add_chan_multi(factors=None, variant="standard")`，不传周期因子时由核心库
按数据长度自动选择多周期层级；`set_chan_thresholds` 可独立调整结构和候选点
阈值。

如果行情源提供交易所 Unix 秒级时间戳，`KlineData(..., timestamps=[...])` 可将
真实时间轴传入图表；实时更新使用 `chart.upsert_kline_timestamped(timestamp, date,
open, high, low, close, volume)`，可保持交易日历、缺口和浮窗时间。旧版
`upsert_kline()`/`upsert_klines()` 仍可用于 date-only 数据。

大数据量浏览器输出默认使用 `chart.to_webgl_html()`：WebGL2 实例化绘制失败时降级到 Canvas 2D。
如需显式启用 WebGPU，可使用 `chart.to_webgpu_html()`，其链路为 WebGPU/WGSL → WebGL2 → Canvas 2D；指标、缠论和文字
保留 Canvas overlay。两个入口生成同一份可复现图表协议。
Finkit 不负责行情数据源或交易连接，宿主应用只需注入标准化的 OHLCV、时间戳和
事件数据。

交易所年度日历可直接通过 `resolve_market_session_csv(csv, market, timestamp,
timezone=None)` 解析。CSV 使用 `date,status,sessions` 三列；例如：

```text
date,status,sessions
2026-01-01,closed,
2026-01-02,open,09:30-11:30;13:00-15:00
```

该入口与 Rust、Node、WASM 共用日期、时区、跨午夜 session 和严格校验逻辑；需要
`source/revision` 审计元数据时使用 JSON 日历配置。

多周期结构可由核心库预先计算后注入 Rust 图表；如需在图表中显示高周期
的分型、信号和背驰标注，可在 `add_chan` 中设置
`show_multi_timeframe_annotations=True`。自定义指标序列通过 Rust
`KlineChart.set_custom_indicator_series(name, values)` 注册，序列长度必须
与源数据一致，概览聚合时会按 `source_ranges` 取每个桶的最新值。
JSON 导出现在包含与当前图元一致的 `data`、`revision`、`source_offset` 和
`source_ranges`，便于 WASM/原生前端直接复用数据窗和聚合索引。

The overlay is disabled by default. The initial implementation uses strict
three-bar fractals and a conservative three-stroke segment definition; the
rules and next-stage extension points are recorded in
[架构文档索引](README.md) 所列的图表相关文档。（原 `docs/chan-visualization-roadmap-zh.md`
路线图已于 2026-10-10 从工作树删除，可用
`git log --diff-filter=D -- docs/chan-visualization-roadmap-zh.md` 恢复。）

## Handling warm-up values

```python
ready = np.isfinite(sma20) & np.isfinite(rsi14)
strategy_signal = np.zeros(close.size, dtype=bool)
strategy_signal[ready] = (close[ready] > sma20[ready]) & (rsi14[ready] > 50)
```

Do not treat leading `NaN` values as a calculation failure; they represent insufficient lookback history for many rolling indicators.

## Formula backend selection

Python formula calls keep their binding default (`tree`) unless a backend is
explicitly selected. The Rust `FormulaEngine` itself defaults to `auto`, which
chooses a backend for eligible repeated workloads. Query or normalize the
Python binding backend name with `formula_backend`; pass `backend="plan"` to
select compiled-plan execution explicitly:

```python
ta.formula_backend()  # "tree"
ta.formula_backend("PLAN")  # "plan" (names are case-insensitive)
result = ta.formula_eval(
    "MA(CLOSE, 20)", open_, high, low, close, volume, backend="plan"
)
```

`formula_eval_dialect` accepts the same `backend` keyword. Unknown backend
names raise `ValueError`; a Plan path that cannot serve an entry fails loudly
with `NotImplementedError`. Existing calls with no backend argument retain
Tree behavior.

## `CompiledFormula`

Use `CompiledFormula` when the same formula is executed repeatedly. The object keeps the parsed/optimized plan and formula-engine caches alive across calls.

```python
plan = ta.CompiledFormula("MA(CLOSE, 20)")
result = plan.eval(open_, high, low, close, volume)
ma20 = result["__result__"]
```

For reusable custom combinations, use the shared registry contract:

```python
registry = ta.FormulaRegistry()
registry.register("ZMA", ["X", "N"], "MA(X, N) + EMA(X, N)")
plan = registry.compile("ZMA(CLOSE, 20)")
result = plan.eval(open_, high, low, close, volume)
```

Registered components are expression-only, can be nested, cannot shadow
built-ins, and are bounded during expansion to prevent accidental recursive
formula graphs.

### `eval()`

`eval()` copies the input arrays into an owned formula context. This is the correct starting point when you plan to call `append_bar()` later.

```python
plan.eval(open_, high, low, close, volume)
plan.reserve_bars(10000)
plan.append_bar(101.0, 103.0, 100.0, 102.5, 1_200_000.0)
latest = plan.eval_last()
```

### `eval_zero_copy()`

`eval_zero_copy()` borrows contiguous `float64` NumPy OHLCV buffers for the synchronous evaluation:

```python
out = plan.eval_zero_copy(open_, high, low, close, volume)
value = out["__result__"]
```

Rules:

- every required input must be a contiguous, one-dimensional `float64` NumPy array;
- all arrays must have equal length and be non-empty;
- keep the arrays alive and do not concurrently resize/mutate them while the call is executing;
- direct fast-path formulas can avoid input materialization, while complex formulas may allocate intermediate arrays;
- `eval_zero_copy()` does not establish the retained streaming context used by `append_bar()`.

### `eval_range()`

Evaluate `[start, end)`:

```python
out = plan.eval_range(
    open_, high, low, close, volume,
    900, 1000,
)
```

The runtime uses dependency/lookback information to include the required prefix conservatively.

For high-frequency chart-window refreshes, use `eval_range_zero_copy()` with
contiguous float64 arrays. It borrows the full input history, computes the
required dependency window, and does not create a retained owned context:

```python
out = plan.eval_range_zero_copy(
    open_, high, low, close, volume,
    900, 1000,
)["__result__"]
```

### `eval_last()`

With arrays:

```python
latest = plan.eval_last(open_, high, low, close, volume)
```

Or reuse a context created by `eval()` / `eval_range()`:

```python
plan.eval(open_, high, low, close, volume)
latest = plan.eval_last()
```

### `append_bar()`, `reserve_bars()`, `reset()`

```python
plan.eval(open_, high, low, close, volume)
plan.reserve_bars(5000)
plan.append_bar(102.0, 104.0, 101.0, 103.5, 900_000.0)
latest = plan.eval_last()
plan.reset()
```

`reset()` removes the retained market context but does not discard the compiled formula itself.

### `analyze()` and `compatibility_report()`

Inspect a formula before running it:

```python
analysis = plan.analyze()
print(analysis["required_lookback"], analysis["supports_streaming"])
report = plan.compatibility_report("tdx")
print(report["sma_policy"], report["functions"])
```

The analysis identifies input dependencies, stateful and future-data functions,
side effects, unknown functions and conservative streaming suitability. The
compatibility report identifies terminal semantic policies and marks each
function as exact, near, approximate, host-required or unsupported.

## Formula result dictionaries

`eval()` can return named formula variables plus `__result__`. Internal common-subexpression variables are filtered from the Python-facing dictionary.

```python
out = plan.eval(open_, high, low, close, volume)
print(out.keys())
print(out["__result__"][-1])
```

See [formula-runtime.md](formula-runtime.md) and [formula-runtime-contract.md](formula-runtime-contract.md) for the detailed contract.

## Formula templates and factor library

The built-in template catalog is exposed as plain dictionaries, so the same
three entry points work from every binding:

```python
ta.formula_list_categories()         # [{"category": "MovingAverage", "count": 13}, ...]
hits = ta.formula_search_templates("ma")
tpl  = ta.formula_get_template("ma_cross")
print(tpl["name"], tpl["category"], tpl["formula"])
print(tpl["parameters"])   # {"SHORT": {"default": 2.0, "min": 60.0, "max": 5.0}, ...}
```

Each template has `name`, `category`, `description`, `formula` and
`parameters`; `parameters` maps a parameter name to its `default` / `min` /
`max`. `formula_search_templates(query)` matches on name, category, description
and source text, so a short query can return a large result set — filter
client-side before rendering.

The bundled factor libraries are reached through one entry point that takes a
**required** library name:

```python
alpha158 = ta.factor_library("alpha158")        # 158 factors
gtja191 = ta.factor_library("gtja_alpha191")    # 191 experimental panel factors
```

`ta.factor_catalog()` provides one versioned inventory for callable feature
sets, factor libraries, factor-return models, and external data adapters. Each
entry distinguishes directly callable code from connectors that need an
optional package or caller-downloaded data; it includes stable namespaced IDs,
input fields, source links, and data-term notes without embedding formula text
or dataset rows.

```python
catalog = ta.factor_catalog()
catalog["schema_version"]
libraries = [
    entry for entry in catalog["entries"]
    if entry["kind"] == "factor_library"
]
[(entry["name"], entry["factor_count"], entry["availability"]) for entry in libraries]
```

The Qlib Alpha158 and Alpha360 input feature sets have a separate entry point
because they return two-dimensional matrices rather than formula alpha signals:

```python
alpha158 = ta.feature_set("alpha158")
matrix158 = alpha158.evaluate(
    open=open_, high=high, low=low, close=close,
    vwap=vwap, volume=volume,
)  # NumPy float64, shape (time, 158), Qlib order

alpha360 = ta.feature_set("alpha360")
matrix360 = alpha360.evaluate(
    open=open_, high=high, low=low, close=close,
    vwap=vwap, volume=volume,
)  # NumPy float64, shape (time, 360)
alpha360.names()  # CLOSE59..CLOSE0, OPEN59..OPEN0, ..., VOLUME0
```

### Portfolio factor-return models

Classic asset-pricing models are exposed separately from per-security factor
libraries. Supply aligned **asset excess returns** and the model's factor-return
columns; this estimates an intercept and factor exposures but does not download
or construct the underlying portfolio returns.

```python
model = ta.factor_model("carhart4")
fit = model.fit(
    asset_excess_returns,
    {
        "mkt_rf": market_excess,
        "smb": size,
        "hml": value,
        "umd": momentum,
    },
)
fit["alpha"], fit["exposures"], fit["r_squared"]
```

Use `available_factor_models()` or `factor_model_catalog()` to inspect
Fama–French 3/5/6, Carhart 4, Hou–Xue–Zhang q/q⁵, China CH3/CH4,
Pástor–Stambaugh, Stambaugh–Yuan, and Fung–Hsieh definitions. CH3 uses
`mkt/smb/vmg`; CH4 adds `pmo`. These specifications fit caller-provided aligned
factor returns and do not reconstruct Chinese factor portfolios. Factor input
columns must use the documented names; non-finite rows are omitted by OLS and
their residual entries remain NaN. Dataset loaders and portfolio construction
remain separate so their data versions and terms are visible.

For OpenAP, `openap_source(revision="Data-Release-2026.10")` wraps the
separately installed upstream client and exposes its signal catalog, firm
characteristics, and portfolio returns. Use `load_french_factor_data(path)` or
`load_aqr_factor_data(path, dataset_id=..., vintage=..., frequency=...,
source_units=...)` for locally downloaded official files. The AQR catalog
includes `bab_equity_factors_daily`, `bab_equity_factors_monthly`,
`qmj_factors_daily`, `qmj_factors_monthly`, `hml_devil_factors_daily`,
`vme_factors_monthly`, `tsmom_factors_monthly`, `momentum_indices_monthly`,
`century_factor_premia_monthly`, and
`commodities_long_run_index_levels_monthly`; `load_aqr_dataset()` remains
available for other files. The named reader records caller-supplied vintage,
frequency, and units without rescaling. The factor entries are research or
hypothetical portfolio data, not live fund returns. Momentum Indices and
Commodities for the Long Run are separately identified index series; the
Momentum Indices entry also carries the source's AQR/S&P rights note.
`load_jkp_dataset(path, dataset_kind="factor_returns", revision=...)` reads
caller-downloaded JKP tables and records source, vintage, data kind, and license
metadata. Public factor/portfolio files are marked CC BY-NC 4.0; WRDS-derived
stock and firm tables are marked as subject to the caller's WRDS/vendor terms.
The adapters preserve units and dates as supplied and do not bundle data. See
[Portfolio factor-return models](factor-models.md) for source, version, and
license boundaries.

For Hou–Xue–Zhang factor returns, `load_hxz_factor_data(path, model="q5",
frequency="monthly", revision=...)` reads a caller-downloaded CSV and records
the q/q5 model, frequency, source units (percent), and vintage. Values are not
rescaled; this adapter does not reconstruct q-factor portfolios from raw
CRSP/Compustat data.

For the China Global-q anomaly-portfolio files, pass one category ZIP with its
category name or a mapping of category names to local ZIP paths:

```python
tables = ta.load_china_global_q_dataset(
    {"momentum": "momentum_monthly_2023.zip",
     "value_versus_growth": "value_versus_growth_monthly_2023.zip"},
    anomaly="momentum/sue_q_1",
)
table = tables["momentum/sue_q_1"]
table.attrs["finkit_factor_dataset"]
```

The reader opens the authors' per-anomaly Excel workbooks inside the ZIP and
retains source units plus category, quintile-sort, weighting, frequency, and
vintage metadata. It reads published portfolio returns; it does not compute
the 469 anomaly signals from raw A-share data, download files, or redistribute
the source data. Cite the authors' paper and check current source terms.

Two additional local readers separate market-level return predictors from
stock-level factors. `load_goyal_welch_predictors(path, vintage=...)` retains
the author-provided series and tags them as time-series predictors of the
aggregate equity premium; the original 2008 monthly set has 14 variables, while
later author vintages may add series. `load_dgtw_dataset(path,
dataset_kind="benchmark_returns")` reads caller-supplied DGTW returns,
assignments, breakpoints, or cell counts. The DGTW source requires a lawful
CRSP/Compustat subscription and attribution; the reader records the condition
but cannot verify a caller's entitlement.

```python
market_predictors = ta.load_goyal_welch_predictors(
    "PredictorData.xlsx", vintage="author-update-2026-10", sheet_name=0
)
dgtw_returns = ta.load_dgtw_dataset(
    "dgtw_benchmark_returns.csv", dataset_kind="benchmark_returns",
    revision="2013-10",
)
```

All six arrays must have the same length. Alpha360 values before a lag has
enough history are `NaN`; its price columns divide the historical field by the
current close, and its volume columns divide historical volume by current
volume plus `1e-12`. Use `ta.available_feature_sets()` to discover supported
names.

The available names are `alpha158`, `amihud`, `classic_fundamental`,
`classic_liquidity`, `classic_momentum`, `classic_risk`, `classic_value`,
`gtja_alpha191`; any other value raises
`unknown factor library \`<name>\`; available: ["alpha158", "amihud", "classic_fundamental", "classic_liquidity", "classic_momentum", "classic_risk", "classic_value", "gtja_alpha191"]`.
The WorldQuant 101 formula set is excluded while redistribution rights remain
unconfirmed; see [the WQ101 notice](NOTICE-WQ101.md).

The Amihud library exposes `ILLIQ_21D` and `ILLIQ_252D` through the panel API.
It averages `abs(daily return) / dollar volume` over a full 21- or 252-session
window, skipping observations with missing returns or non-positive dollar
volume. Returns are decimal simple returns; the panel derives them from close
when no `returns` field is supplied. Supply `dollar_volume` or `amount`; if
omitted, the panel can derive it from `vwap × volume` or `close × volume`. The
result is unscaled and has inverse
currency units. [Amihud (2002)](https://doi.org/10.1016/S1386-4181(01)00024-6)
defines an annual average; these two
fixed rolling horizons are Finkit's explicitly named daily-data variants.

```python
amihud = ta.factor_library("amihud")
illiq = amihud.evaluate_panel(
    "ILLIQ_21D",
    timestamps,
    symbols,
    {"close": close_panel, "dollar_volume": dollar_volume_panel},
)
```

The `classic_liquidity` catalog combines the two Amihud rolling signals with
Roll and Corwin–Schultz daily spread proxies. Roll is reported in price units;
Corwin–Schultz is a proportion averaged over complete rolling windows. Each
daily Corwin–Schultz estimate uses two adjacent bars, so the first valid
21-day (252-day) value is at row 21 (252). See
[Roll (1984)](https://doi.org/10.1111/j.1540-6261.1984.tb03897.x) and
[Corwin–Schultz (2012)](https://doi.org/10.1111/j.1540-6261.2012.01729.x).

```python
liquidity = ta.factor_library("classic_liquidity")
signals = liquidity.evaluate_panel_all(dates, symbols, {
    "close": close_panel,
    "high": high_panel,
    "low": low_panel,
    "volume": volume_panel,
})
```

`classic_momentum` exposes `MOM_3_1`, `MOM_6_1`, `MOM_9_1`, `MOM_12_1`,
`REVERSAL_1M`, and `HIGH_52W`. These are daily per-security proxies using 21
sessions per month and 252 per year, with adjusted close/high inputs; they do
not reconstruct monthly sorts, portfolio weights, or paper returns.

```python
momentum = ta.factor_library("classic_momentum")
signals = momentum.evaluate_panel_all(dates, symbols, {
    "close": close_panel,
    "high": high_panel,
})
```

`classic_fundamental` exposes accounting characteristic proxies for accruals,
gross profitability, asset growth, and one-year share issuance. Supply fields
that are already aligned to the date each filing became public; `prior_*`
fields must refer to the comparable prior fiscal period. The library does not
fetch statements, infer filing availability, handle restatements, or construct
paper portfolios. These are named per-security signals, not a full replication
of the source studies.

```python
fundamental = ta.factor_library("classic_fundamental")
signals = fundamental.evaluate_panel_all(dates, symbols, {
    "net_income": net_income_pit,
    "cash_flow_operations": operating_cash_flow_pit,
    "average_total_assets": average_assets_pit,
    "gross_profit": gross_profit_pit,
    "total_assets": total_assets_pit,
    "prior_total_assets": prior_fiscal_assets_pit,
    "shares_outstanding": split_adjusted_shares_pit,
    "prior_shares_outstanding": prior_fiscal_shares_pit,
})
```

`classic_value` exposes five point-in-time per-security ratios: book-to-market,
earnings-to-price, cash-flow-to-price, sales-to-price, and dividend yield.
Provide numerator fields already aligned to public availability dates, and a
same-currency market-cap panel. The catalog does not sort securities or build
the Fama–French HML portfolio.

```python
value = ta.factor_library("classic_value")
signals = value.evaluate_panel_all(dates, symbols, {
    "book_equity": book_equity_pit,
    "trailing_earnings": earnings_ttm_pit,
    "cash_flow_operations": operating_cash_flow_ttm_pit,
    "trailing_revenue": revenue_ttm_pit,
    "trailing_dividends": dividends_ttm_pit,
    "market_cap": market_cap,
})
```

`classic_risk` exposes 21/63/252-session sample realized volatility, a
252-session market beta, and the maximum daily return over 21 sessions. Supply
same-frequency, same-currency simple-return panels named `returns` and
`market_returns`. Volatility is in daily-return units and is not annualized;
21 sessions is an explicit proxy for a calendar month. These are per-security
characteristics, not the source papers' portfolio returns.

```python
risk = ta.factor_library("classic_risk")
signals = risk.evaluate_panel_all(dates, symbols, {
    "returns": stock_simple_returns,
    "market_returns": market_simple_returns,
})
```

`factor_library` returns a `FactorLibrary` object, not a list. It supports
`len()` and `in`, but it is **not iterable and not subscriptable** — use
`names()` to enumerate the factors it contains:

```python
lib = ta.factor_library("gtja_alpha191")
len(lib)                      # 191
lib.names()                   # all names, ascending
lib.describe("Alpha1")        # metadata for one factor
values = lib.evaluate_panel("Alpha1", dates, symbols, fields)
```

`evaluate_all(...)` is strict for the library's single-series subset: it raises
an error listing every missing field by factor rather than returning an
incomplete dictionary. Use `missing_series_inputs(names)` before evaluation to
inspect requirements. `evaluate_available(...)` is the explicit partial-sweep
alternative. `evaluate_panel_all(...)` evaluates every panel factor and errors
if required fields are absent.

GTJA Alpha191 follows the same catalog API and requires panel execution because
`RANK` is cross-sectional. Use `gtja191.evaluate_panel("Alpha1", dates,
symbols, fields)` or `gtja191.evaluate_panel_all(dates, symbols, fields)`. The
required inputs and known formula ambiguities are listed in
[GTJA Alpha191](gtja-alpha191.md). The experimental catalog exposes all 191
entries; redistribution rights remain unconfirmed. See the packaged
[GTJA notice](NOTICE-GTJA-ALPHA191.md).

The panel entry point takes one two-dimensional array per input field. Arrays
must be C-contiguous and have shape `(time, symbols)`; `timestamps` and
`symbols` define the axis order returned by the result:

```python
import numpy as np
import finkit as ta

dates = np.arange(100, dtype=np.int64)
symbols = ["AAA", "BBB"]
close_panel = np.ascontiguousarray(
    np.arange(100 * 2, dtype=np.float64).reshape(100, 2) + 100.0
)
lib = ta.factor_library("gtja_alpha191")
values = lib.evaluate_panel(
    "Alpha1",
    dates,
    symbols,
    {
        "open": np.ascontiguousarray(close_panel * 0.998),
        "close": close_panel,
        "volume": np.ascontiguousarray(close_panel * 100.0 + 1000.0),
    },
)  # shape (time, symbols)
```

To compile formulas supplied by your application, create an in-memory library
from a name-to-expression mapping. The package does not bundle or register these
expressions in its built-in catalogs. `evaluate_panel_all` evaluates the full
mapping on aligned `(time, symbols)` matrices:

```python
custom = ta.factor_library_from_expressions(
    "research-pack",
    {
        "momentum": "CLOSE / REF(CLOSE, 5) - 1",
        "cross_sectional_momentum": "CS_RANK(CLOSE / REF(CLOSE, 5) - 1)",
    },
)
values = custom.evaluate_panel_all(
    dates,
    symbols,
    {"close": np.ascontiguousarray(close_panel, dtype=np.float64)},
)
values["cross_sectional_momentum"].shape  # (time, symbols)
```

The caller owns the formula source, data conventions, and any rights required
to use it. Custom expressions are separate from Finkit's built-in catalogs.

For custom calculations, `ta.evaluate_panel_formula(expression, timestamps,
symbols, fields)` uses the same matrix contract without requiring a built-in
factor name. In a panel expression, `RANK(x)` or `CS_RANK(x)` ranks across
symbols on each date; `TS_RANK(x, n)` ranks within each symbol's rolling
window. Rolling functions such as `MA` and `REF` run down symbol columns.
`INDNEUTRALIZE(x, group)` uses numeric group codes and computes means within
each group on each date. Caller-supplied expressions remain supported; the
WorldQuant formula corpus itself is excluded while its redistribution rights
remain unconfirmed.

The panel evaluator also accepts the paper's conditional expression syntax
(`condition ? yes : no`), generic operator spellings (`SIGNEDPOWER`, `MIN`,
`MAX`, `STDDEV`), and dotted classification fields such as
`IndClass.subindustry`. In this panel context, `MIN(x, d)` and `MAX(x, d)` are
rolling time-series reducers when `d` is a scalar window; `MIN(x, y)` and
`MAX(x, y)` keep their element-wise behavior when the second argument is a
panel-valued series. `STDDEV(x, d)` uses the sample rolling deviation used by
the existing formula transcription. Non-integer rolling windows are floored.
For dotted group names, supply a numeric panel column named `sector`,
`industry`, or `subindustry`; the evaluator also accepts the full dotted
`IndClass.*` spelling. `cap` is needed by Alpha56. `dollar_volume` or `amount`
is recommended for `ADV{d}`; if omitted, the engine derives it from
`close * volume`.

If `RETURNS` is not supplied, it is derived from each symbol's close-to-close
price ratio. If `ADV{d}` is not supplied, it is the full-window mean of
`DOLLAR_VOLUME` (or `AMOUNT`); when neither is present, the engine derives
dollar volume from `CLOSE * VOLUME`. Supply adjusted prices and volume when that
is the intended market-data convention.

`FactorLibrary` can load either a built-in catalog or a caller-supplied mapping
with `factor_library_from_expressions`. `FormulaRegistry` remains available for
reusable parameterized formula components (`register` / `unregister` / `compile`
/ `names`).

## Pandas

Pandas is optional. Explicit NumPy conversion is the simplest integration:

```python
import pandas as pd
import numpy as np
import finkit as ta

frame = pd.DataFrame({"close": np.arange(1.0, 101.0)})
close = frame["close"].to_numpy(dtype=np.float64, copy=False)
frame["rsi14"] = ta.rsi(close, timeperiod=14)
```

The Python package also contains an optional `TaAccessor`. Install pandas when using/testing it:

```bash
python -m pip install pandas
python -m pytest ffi/python-binding/tests/test_accessor.py -q
```

## Stable exceptions

The Python wrapper exposes:

- `FinkitError`;
- `InsufficientDataError`;
- `InvalidParameterError`;
- `IndicatorNotFoundError`.

Common native validation failures are translated at the package boundary. Invalid MACD periods, invalid period arguments, insufficient data, and empty inputs should be handled explicitly in application code.

## Patterns

```python
doji = ta.cdl_doji(open_, high, low, close)
hammer = ta.cdl_hammer(open_, high, low, close)
engulfing = ta.cdl_engulfing(open_, high, low, close)

heads = ta.detect_head_shoulders(high)
double_tops = ta.detect_double_top(high)
```

Pattern algorithms have lookbacks; an initial region with no pattern signal is expected.

## Build a wheel locally

```bash
cd ffi/python-binding
maturin build --release --locked --out dist --compatibility pypi --interpreter python
```

Install the generated wheel from a clean directory and run tests against the installed package. Avoid verifying from a working directory that can shadow the installed `finkit` package.

## CI release behavior

The Python Wheels workflow:

1. builds the four v0.6.0 platform wheels;
2. installs/tests each platform wheel outside the source tree;
3. reuses the Linux ABI3 wheel across CPython 3.8-3.14 compatibility jobs;
4. validates package version, wheel metadata, and platform coverage;
5. on the explicit release path, builds the `.crate`, Linux CLI, checksum file, and creates/updates the GitHub Release.

A normal pull request does not publish Release assets.

## Troubleshooting

### `is not a supported wheel on this platform`

```bash
python -VV
python -c "import platform; print(platform.system(), platform.machine())"
```

Match OS and CPU architecture. ABI3 spans supported CPython minor versions; it does not span OS/architecture boundaries.

### `ModuleNotFoundError: No module named 'finkit'`

```bash
python -m pip show finkit
python -c "import sys; print(sys.executable)"
```

Confirm that pip and Python use the same environment, and test outside the repository/source package directory.

### NumPy import/ABI failure

```bash
python -m pip install --upgrade pip numpy
python -m pip install --force-reinstall qx-finkit
```

### `eval_zero_copy()` rejects an array

Normalize it:

```python
arr = np.ascontiguousarray(arr, dtype=np.float64)
```

Also ensure every OHLCV array is one-dimensional and the lengths match.

## Related documentation

- [Complete usage guide](usage.md)
- [Installation](installation.md)
- [Formula engine](formula.md)
- [Formula runtime](formula-runtime.md)
- [Indicators](indicators.md)
- [Python binding source README](../ffi/python-binding/README.md)
