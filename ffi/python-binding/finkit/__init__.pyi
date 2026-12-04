"""Type stubs for finkit Python bindings.

Hand-maintained type hints for the native Rust extension module.

This stub is intentionally partial: it covers the documented surface rather than
all 400+ exported names. `__all__` is declared without a literal value on
purpose -- the runtime computes it from the native module, so a frozen list here
would silently rot. `scripts/check_python_stub.py` asserts that every class and
function declared below actually exists in the built extension.
"""

from typing import Any, Dict, List, Mapping, Optional, Sequence, Tuple, Union
import numpy as np
from numpy.typing import NDArray

# Type aliases
ArrayLike = Union[NDArray[np.floating], List[float], Tuple[float, ...]]
Array1D = NDArray[np.floating]
# The chart-construction indicators return a discrete state column (1 / 0 / -1)
# alongside their price line; that column crosses the boundary as int32.
Array1D_INT = NDArray[np.integer]

class OpenAPSource:
    """Version-pinnable adapter to the separately installed OpenAP client."""
    release: Optional[str]
    def __init__(self, release: Optional[Union[int, str]] = ..., *, revision: Optional[str] = ...) -> None: ...
    def catalog(self, backend: str = ...) -> Any: ...
    def list_portfolios(self) -> Any: ...
    def signals(self, names: Optional[Union[str, Sequence[str]]] = ..., *, backend: str = ...) -> Any: ...
    def portfolio_returns(self, portfolio: str = ..., *, predictors: Optional[Union[str, Sequence[str]]] = ..., backend: str = ...) -> Any: ...

def openap_source(release: Optional[Union[int, str]] = ..., *, revision: Optional[str] = ...) -> OpenAPSource:
    """Create an OpenAP data client pinned to a release or Hugging Face revision."""
    ...

def read_factor_dataset(
    path: Union[str, Any], *, sheet_name: Any = ..., source: Optional[str] = ...,
    as_of: Optional[str] = ..., **read_options: Any
) -> Any:
    """Read a local CSV, ZIP, Excel, Parquet, or Feather factor table with pandas."""
    ...

def load_aqr_dataset(path: Union[str, Any], *, sheet_name: Any = ..., as_of: Optional[str] = ..., **options: Any) -> Any:
    """Read a caller-downloaded AQR workbook."""
    ...

def load_aqr_factor_data(
    path: Union[str, Any], *, dataset_id: str, vintage: str, frequency: str,
    source_units: str, as_of: Optional[str] = ..., data_license: Optional[str] = ...,
    sheet_name: Any = ..., **options: Any
) -> Any:
    """Read a named, version-pinned AQR factor dataset from a local file."""
    ...

def load_french_factor_data(path: Union[str, Any], *, as_of: Optional[str] = ..., **options: Any) -> Any:
    """Read a caller-downloaded Ken French factor CSV or ZIP file."""
    ...

def load_fixed_income_factor_data(
    path: Union[str, Any], *, factor_family: str, vintage: str,
    frequency: str = ..., as_of: Optional[str] = ..., source_units: Optional[str] = ...,
    data_license: Optional[str] = ..., sheet_name: Any = ..., **options: Any
) -> Any:
    """Read version-pinned fixed-income factor or predictor series from a local file."""
    ...

def load_option_factor_data(
    path: Union[str, Any], *, factor_kind: str, revision: str,
    frequency: str = ..., maturity_rule: str,
    surface_convention: Optional[str] = ..., realized_variance_method: Optional[str] = ...,
    underlying_universe: Optional[str] = ..., as_of: Optional[str] = ...,
    source: Optional[str] = ..., source_units: Optional[str] = ...,
    data_license: Optional[str] = ..., sheet_name: Any = ..., **options: Any
) -> Any:
    """Read option-factor inputs with pinned surface, maturity, and variance conventions."""
    ...

def load_goyal_welch_predictors(
    path: Union[str, Any], *, vintage: str = ..., frequency: str = ...,
    as_of: Optional[str] = ..., data_license: Optional[str] = ..., sheet_name: Any = ...,
    **options: Any
) -> Any:
    """Read Welch–Goyal market-premium time-series predictors from a local file."""
    ...

def load_dgtw_dataset(
    path: Union[str, Any], *, dataset_kind: str = ..., revision: Optional[str] = ...,
    as_of: Optional[str] = ..., data_license: Optional[str] = ..., **options: Any
) -> Any:
    """Read caller-downloaded DGTW benchmark tables with source metadata."""
    ...

def load_jkp_dataset(
    path: Union[str, Any], *, dataset_kind: str = ..., revision: Optional[str] = ...,
    as_of: Optional[str] = ..., data_license: Optional[str] = ..., sheet_name: Any = ...,
    **options: Any
) -> Any:
    """Read a caller-downloaded JKP table and attach source and license metadata."""
    ...


def load_hxz_factor_data(
    path: Union[str, Any], *, model: str = ..., frequency: str = ...,
    revision: Optional[str] = ..., as_of: Optional[str] = ...,
    data_license: Optional[str] = ..., **options: Any
) -> Any:
    """Read caller-downloaded Hou–Xue–Zhang Global-q q/q5 factor returns."""
    ...


def load_china_global_q_dataset(
    path_or_paths: Union[str, Any, Mapping[str, Union[str, Any]]],
    *, category: Optional[str] = ..., anomaly: Optional[str] = ...,
    as_of: Optional[str] = ..., sheet_name: Any = ..., **read_options: Any
) -> Dict[str, Any]:
    """Read caller-downloaded China Global-q quintile portfolio workbooks."""
    ...


def load_pastor_stambaugh_dataset(path: Union[str, Any], *, as_of: Optional[str] = ...) -> Any:
    """Read the authors' monthly Pástor–Stambaugh liquidity data file."""
    ...

def resolve_market_session(
    market: str,
    timestamp: int,
    timezone: Optional[str] = ...,
    holidays: Optional[List[str]] = ...,
    sessions: Optional[List[Tuple[int, int]]] = ...,
    special_sessions: Optional[List[Tuple[str, List[Tuple[int, int]]]]] = ...,
) -> Optional[Dict[str, Any]]:
    """Resolve a Unix timestamp using a built-in market calendar preset."""
    ...

def resolve_market_session_config(config_json: str, timestamp: int) -> Optional[Dict[str, Any]]:
    """Resolve a Unix timestamp from a versioned JSON exchange calendar."""
    ...

def resolve_market_session_csv(
    csv: str,
    market: str,
    timestamp: int,
    timezone: Optional[str] = ...,
) -> Optional[Dict[str, Any]]:
    """Resolve a Unix timestamp from an exchange-published annual CSV calendar."""
    ...

def compute_composite(
    close: ArrayLike,
    definitions: List[Tuple[str, str, List[str], List[float]]],
    outputs: Optional[List[str]] = ...,
    open: Optional[ArrayLike] = ...,
    high: Optional[ArrayLike] = ...,
    low: Optional[ArrayLike] = ...,
    volume: Optional[ArrayLike] = ...,
) -> Dict[str, Array1D]:
    """Evaluate a dependency-aware graph of custom composite indicators."""
    ...

# ============================================================================
# Overlap Studies
# ============================================================================

def sma(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Simple Moving Average."""
    ...

def ema(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Exponential Moving Average."""
    ...

def wma(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Weighted Moving Average."""
    ...

def dema(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Double Exponential Moving Average."""
    ...

def tema(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Triple Exponential Moving Average."""
    ...

def kama(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Kaufman Adaptive Moving Average."""
    ...

def mama(close: ArrayLike, *, fastlimit: float = 0.5, slowlimit: float = 0.05) -> Tuple[Array1D, Array1D]:
    """MESA Adaptive Moving Average. Returns (mama, fama)."""
    ...

def t3(close: ArrayLike, *, timeperiod: int = 5, vfactor: float = 0.7) -> Array1D:
    """Triple Exponential Moving Average (T3)."""
    ...

def bollinger_bands(close: ArrayLike, *, timeperiod: int = 20, nbdevup: float = 2.0, nbdevdn: float = 2.0, matype: int = 0) -> Tuple[Array1D, Array1D, Array1D]:
    """Bollinger Bands. Returns (upperband, middleband, lowerband)."""
    ...

def sar(high: ArrayLike, low: ArrayLike, *, acceleration: float = 0.02, maximum: float = 0.2) -> Array1D:
    """Parabolic SAR."""
    ...

def sar_with_af(
    high: ArrayLike, low: ArrayLike, *, acceleration: float = 0.02, maximum: float = 0.2
) -> Tuple[Array1D, Array1D]:
    """Parabolic SAR together with its acceleration-factor series."""
    ...

def midpoint(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """MidPoint over period."""
    ...

def midprice(high: ArrayLike, low: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Midprice over period."""
    ...

# ============================================================================
# Momentum Indicators
# ============================================================================

def rsi(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Relative Strength Index."""
    ...

def macd(close: ArrayLike, *, fastperiod: int = 12, slowperiod: int = 26, signalperiod: int = 9) -> Tuple[Array1D, Array1D, Array1D]:
    """MACD. Returns (macd, signal, hist)."""
    ...

def stoch(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, fastk_period: int = 5, slowk_period: int = 3, slowk_matype: int = 0, slowd_period: int = 3, slowd_matype: int = 0) -> Tuple[Array1D, Array1D]:
    """Stochastic. Returns (slowk, slowd)."""
    ...

def adx(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Average Directional Movement Index."""
    ...

def aroon(high: ArrayLike, low: ArrayLike, *, timeperiod: int = 14) -> Tuple[Array1D, Array1D]:
    """Aroon. Returns (aroondown, aroonup)."""
    ...

def cci(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Commodity Channel Index."""
    ...

def mom(close: ArrayLike, *, timeperiod: int = 10) -> Array1D:
    """Momentum."""
    ...

def roc(close: ArrayLike, *, timeperiod: int = 10) -> Array1D:
    """Rate of change."""
    ...

def willr(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Williams' %R."""
    ...

def apo(close: ArrayLike, *, fastperiod: int = 12, slowperiod: int = 26, matype: int = 1) -> Array1D:
    """Absolute Price Oscillator."""
    ...

def bop(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Balance Of Power."""
    ...

def cmo(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Chande Momentum Oscillator."""
    ...

def dx(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Directional Movement Index."""
    ...

def mfi(high: ArrayLike, low: ArrayLike, close: ArrayLike, volume: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Money Flow Index."""
    ...

def minus_di(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Minus Directional Indicator."""
    ...

def minus_dm(high: ArrayLike, low: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Minus Directional Movement."""
    ...

def plus_di(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Plus Directional Indicator."""
    ...

def plus_dm(high: ArrayLike, low: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Plus Directional Movement."""
    ...

def trix(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """1-day Rate-Of-Change (ROC) of a Triple Smooth EMA."""
    ...

# ============================================================================
# Cycle Indicators
# ============================================================================

def ht_dcperiod(close: ArrayLike) -> Array1D:
    """Hilbert Transform - Dominant Cycle Period."""
    ...

def ht_dcphase(close: ArrayLike) -> Array1D:
    """Hilbert Transform - Dominant Cycle Phase."""
    ...

def ht_phasor(close: ArrayLike) -> Tuple[Array1D, Array1D]:
    """Hilbert Transform - Phasor Components. Returns (inphase, quadrature)."""
    ...

def ht_sine(close: ArrayLike) -> Tuple[Array1D, Array1D]:
    """Hilbert Transform - SineWave. Returns (sine, leadsine)."""
    ...

def ht_trendmode(close: ArrayLike) -> Array1D:
    """Hilbert Transform - Trend vs Cycle Mode."""
    ...

def ht_trendline(close: ArrayLike) -> Array1D:
    """Hilbert Transform - Instantaneous Trendline."""
    ...

# ============================================================================
# Volume Indicators
# ============================================================================

def obv(close: ArrayLike, volume: ArrayLike) -> Array1D:
    """On Balance Volume."""
    ...

def ad(high: ArrayLike, low: ArrayLike, close: ArrayLike, volume: ArrayLike) -> Array1D:
    """Chaikin A/D Line."""
    ...

def adosc(high: ArrayLike, low: ArrayLike, close: ArrayLike, volume: ArrayLike, *, fastperiod: int = 3, slowperiod: int = 10) -> Array1D:
    """Chaikin A/D Oscillator."""
    ...

# ============================================================================
# Volatility Indicators
# ============================================================================

def atr(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Average True Range."""
    ...

def natr(high: ArrayLike, low: ArrayLike, close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Normalized Average True Range."""
    ...

def trange(high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """True Range."""
    ...

# ============================================================================
# Pattern Recognition
# ============================================================================

def cdl2crows(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Two Crows."""
    ...

def cdl3blackcrows(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Three Black Crows."""
    ...

def cdl3inside(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Three Inside Up/Down."""
    ...

def cdl3linestrike(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Three-Line Strike."""
    ...

def cdl3outside(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Three Outside Up/Down."""
    ...

def cdl3starsinsouth(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Three Stars In The South."""
    ...

def cdl3whitesoldiers(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Three Advancing White Soldiers."""
    ...

def cdlabandonedbaby(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.3) -> Array1D:
    """Abandoned Baby."""
    ...

def cdladvanceblock(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Advance Block."""
    ...

def cdlbelthold(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Belt-hold."""
    ...

def cdlbreakaway(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Breakaway."""
    ...

def cdlclosingmarubozu(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Closing Marubozu."""
    ...

def cdlconcealbabyswall(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Concealing Baby Swallow."""
    ...

def cdlcounterattack(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Counterattack."""
    ...

def cdldarkcloudcover(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.5) -> Array1D:
    """Dark Cloud Cover."""
    ...

def cdldoji(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Doji."""
    ...

def cdldojistar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Doji Star."""
    ...

def cdldragonflydoji(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Dragonfly Doji."""
    ...

def cdlengulfing(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Engulfing Pattern."""
    ...

def cdleveningdojistar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.3) -> Array1D:
    """Evening Doji Star."""
    ...

def cdleveningstar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.3) -> Array1D:
    """Evening Star."""
    ...

def cdlgapsidesidewhite(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Up/Down-gap side-by-side white lines."""
    ...

def cdlgravestonedoji(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Gravestone Doji."""
    ...

def cdlhammer(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Hammer."""
    ...

def cdlhangingman(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Hanging Man."""
    ...

def cdlharami(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Harami Pattern."""
    ...

def cdlharamicross(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Harami Cross Pattern."""
    ...

def cdlhighwave(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """High-Wave Candle."""
    ...

def cdlhikkake(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Hikkake Pattern."""
    ...

def cdlhikkakemod(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Hikkake Modified Pattern."""
    ...

def cdlhomingpigeon(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Homing Pigeon."""
    ...

def cdlidentical3crows(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Identical Three Crows."""
    ...

def cdlinneck(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """In-Neck Pattern."""
    ...

def cdlinvertedhammer(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Inverted Hammer."""
    ...

def cdlkicking(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Kicking."""
    ...

def cdlkickingbylength(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Kicking - bull/bear determined by the longer marubozu."""
    ...

def cdlladderbottom(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Ladder Bottom."""
    ...

def cdllongleggeddoji(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Long Legged Doji."""
    ...

def cdllongline(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Long Line Candle."""
    ...

def cdlmarubozu(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Marubozu."""
    ...

def cdlmatchinglow(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Matching Low."""
    ...

def cdlmathold(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.5) -> Array1D:
    """Mat Hold."""
    ...

def cdlmorningdojistar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.3) -> Array1D:
    """Morning Doji Star."""
    ...

def cdlmorningstar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike, *, penetration: float = 0.3) -> Array1D:
    """Morning Star."""
    ...

def cdlonneck(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """On-Neck Pattern."""
    ...

def cdlpiercing(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Piercing Pattern."""
    ...

def cdlrickshawman(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Rickshaw Man."""
    ...

def cdlrisefall3methods(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Rising/Falling Three Methods."""
    ...

def cdlseparatinglines(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Separating Lines."""
    ...

def cdlshootingstar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Shooting Star."""
    ...

def cdlshortline(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Short Line Candle."""
    ...

def cdlspinningtop(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Spinning Top."""
    ...

def cdlstalledpattern(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Stalled Pattern."""
    ...

def cdlsticksandwich(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Stick Sandwich."""
    ...

def cdltakuri(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Takuri (Dragonfly Doji with very long lower shadow)."""
    ...

def cdltasukigap(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Tasuki Gap."""
    ...

def cdlthrusting(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Thrusting Pattern."""
    ...

def cdltristar(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Tristar Pattern."""
    ...

def cdlunique3river(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Unique 3 River."""
    ...

def cdlupsidegap2crows(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Upside Gap Two Crows."""
    ...

def cdlxsidegap3methods(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Upside/Downside Gap Three Methods."""
    ...

# ============================================================================
# Statistic Functions
# ============================================================================

def beta(high: ArrayLike, low: ArrayLike, *, timeperiod: int = 5) -> Array1D:
    """Beta."""
    ...

def correl(high: ArrayLike, low: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Pearson's Correlation Coefficient (r)."""
    ...

def linearreg(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Linear Regression."""
    ...

def linearreg_angle(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Linear Regression Angle."""
    ...

def linearreg_intercept(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Linear Regression Intercept."""
    ...

def linearreg_slope(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Linear Regression Slope."""
    ...

def stddev(close: ArrayLike, *, timeperiod: int = 5, nbdev: float = 1.0) -> Array1D:
    """Standard Deviation."""
    ...

def tsf(close: ArrayLike, *, timeperiod: int = 14) -> Array1D:
    """Time Series Forecast."""
    ...

def var(close: ArrayLike, *, timeperiod: int = 5, nbdev: float = 1.0) -> Array1D:
    """Variance."""
    ...

# ============================================================================
# Price Transform
# ============================================================================

def avgprice(open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Average Price."""
    ...

def medprice(high: ArrayLike, low: ArrayLike) -> Array1D:
    """Median Price."""
    ...

def typprice(high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Typical Price."""
    ...

def wclprice(high: ArrayLike, low: ArrayLike, close: ArrayLike) -> Array1D:
    """Weighted Close Price."""
    ...

# ============================================================================
# Math Transform
# ============================================================================

def add(high: ArrayLike, low: ArrayLike) -> Array1D:
    """Vector Arithmetic Add."""
    ...

def div(high: ArrayLike, low: ArrayLike) -> Array1D:
    """Vector Arithmetic Div."""
    ...

def max(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Highest value over a specified period."""
    ...

def maxindex(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Index of highest value over a specified period."""
    ...

def min(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Lowest value over a specified period."""
    ...

def minindex(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Index of lowest value over a specified period."""
    ...

def minmax(close: ArrayLike, *, timeperiod: int = 30) -> Tuple[Array1D, Array1D]:
    """Lowest and highest values over a specified period. Returns (min, max)."""
    ...

def minmaxindex(close: ArrayLike, *, timeperiod: int = 30) -> Tuple[Array1D, Array1D]:
    """Indexes of lowest and highest values over a specified period. Returns (minidx, maxidx)."""
    ...

def mult(high: ArrayLike, low: ArrayLike) -> Array1D:
    """Vector Arithmetic Mult."""
    ...

def sub(high: ArrayLike, low: ArrayLike) -> Array1D:
    """Vector Arithmetic Subtraction."""
    ...

def sum(close: ArrayLike, *, timeperiod: int = 30) -> Array1D:
    """Summation."""
    ...

# ============================================================================
# Math Operators
# ============================================================================

def acos(close: ArrayLike) -> Array1D:
    """Vector Trigonometric ACos."""
    ...

def asin(close: ArrayLike) -> Array1D:
    """Vector Trigonometric ASin."""
    ...

def atan(close: ArrayLike) -> Array1D:
    """Vector Trigonometric ATan."""
    ...

def ceil(close: ArrayLike) -> Array1D:
    """Vector Ceil."""
    ...

def cos(close: ArrayLike) -> Array1D:
    """Vector Trigonometric Cos."""
    ...

def cosh(close: ArrayLike) -> Array1D:
    """Vector Trigonometric Cosh."""
    ...

def exp(close: ArrayLike) -> Array1D:
    """Vector Arithmetic Exp."""
    ...

def floor(close: ArrayLike) -> Array1D:
    """Vector Floor."""
    ...

def ln(close: ArrayLike) -> Array1D:
    """Vector Log Natural."""
    ...

def log10(close: ArrayLike) -> Array1D:
    """Vector Log10."""
    ...

def sin(close: ArrayLike) -> Array1D:
    """Vector Trigonometric Sin."""
    ...

def sinh(close: ArrayLike) -> Array1D:
    """Vector Trigonometric Sinh."""
    ...

def sqrt(close: ArrayLike) -> Array1D:
    """Vector Square Root."""
    ...

def tan(close: ArrayLike) -> Array1D:
    """Vector Trigonometric Tan."""
    ...

def tanh(close: ArrayLike) -> Array1D:
    """Vector Trigonometric Tanh."""
    ...

# ============================================================================
# Formula Engine
# ============================================================================

def operation_catalog_json() -> str:
    """Return the versioned language-neutral operation catalog as JSON."""
    ...

def factor_catalog_json() -> str:
    """Return the versioned built-in Factor metadata catalog as JSON."""
    ...

def operation_execute_json(request_json: str) -> str:
    """Execute one registered operation using the shared JSON contract."""
    ...

def composite_execute_json(request_json: str) -> str:
    """Execute a dependency-aware Composite using the shared JSON contract."""
    ...

def factor_execute_json(request_json: str) -> str:
    """Execute built-in factors using the shared compiled-plan contract."""
    ...

def factor_cross_sectional_execute_json(request_json: str) -> str:
    """Execute one cross-sectional Factor using row-major symbol panels."""
    ...

class CompiledFormula:
    """Reusable formula compilation plan for repeated evaluations."""

    def __init__(self, source: str) -> None:
        ...

    @property
    def source(self) -> str:
        ...

    def eval(
        self,
        open: ArrayLike,
        high: ArrayLike,
        low: ArrayLike,
        close: ArrayLike,
        volume: ArrayLike,
        amount: Optional[ArrayLike] = ...,
    ) -> Dict[str, Array1D]:
        """Evaluate the compiled formula and return NumPy arrays."""
        ...

    def eval_owned(
        self,
        open: ArrayLike,
        high: ArrayLike,
        low: ArrayLike,
        close: ArrayLike,
        volume: ArrayLike,
        amount: Optional[ArrayLike] = ...,
    ) -> Dict[str, Array1D]:
        """Evaluate while retaining the copied stream context (append_bar mode)."""
        ...

    def eval_zero_copy(
        self,
        open: ArrayLike,
        high: ArrayLike,
        low: ArrayLike,
        close: ArrayLike,
        volume: ArrayLike,
        amount: Optional[ArrayLike] = ...,
    ) -> Dict[str, Array1D]:
        """Evaluate without copying contiguous NumPy OHLCV inputs."""
        ...

def formula_eval(
    source: str,
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
    amount: Optional[ArrayLike] = ...,
    backend: str = "tree",
) -> Dict[str, Array1D]:
    """Compile and execute a formula once using the selected backend."""
    ...

def formula_backend(backend: Optional[str] = ...) -> str:
    """Return the default formula backend or normalize a requested backend."""
    ...

def formula_eval_dialect(
    source: str,
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
    dialect: str = "alpha_ta",
    amount: Optional[ArrayLike] = ...,
    backend: str = "tree",
) -> Dict[str, Array1D]:
    """Compile and execute a formula using a dialect and selected backend."""
    ...

def formula_eval_contract_json(
    source: str,
    dialect: str,
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
) -> str:
    """Execute a formula using the language-neutral versioned JSON contract."""
    ...

def formula_eval_temporal_contract_json(request_json: str) -> str:
    """Execute the explicit multi-timeframe and point-in-time Formula contract."""
    ...

def formula_eval_panel_contract_json(request_json: str) -> str:
    """Execute a Formula independently for each symbol/timeframe frame."""
    ...

def formula_eval_cross_sectional_contract_json(request_json: str) -> str:
    """Execute explicit CS_* Formula functions across each symbol row."""
    ...

def formula_compatibility_report_json(source: str, terminal: str = "finkit") -> str:
    """Return the shared versioned Formula compatibility report as JSON."""
    ...

def formula_stream_execute_json(request_json: str) -> str:
    """Execute a stateful Formula stream through the shared JSON contract."""
    ...

# ============================================================================
# Visualization
# ============================================================================

class KlineChart:
    """K-line chart visualization."""

    def __init__(
        self,
        data: "KlineData",
        language: str = "zh",
        title: str = "",
        width: int = 1200,
        height: int = 600,
    ) -> None:
        ...

    def set_viewport(
        self,
        start: int = 0,
        end: int = 0,
        pixel_width: int = 1200,
        pixel_height: int = 600,
        overscan_bars: int = 0,
        follow_latest: bool = False,
    ) -> None:
        ...

    def append_kline(
        self, date: str, open: float, high: float, low: float, close: float, volume: float
    ) -> None:
        ...

    def update_last_kline(
        self,
        close: float,
        high: Optional[float] = ...,
        low: Optional[float] = ...,
        volume: Optional[float] = ...,
    ) -> None:
        ...

    def upsert_kline(
        self, date: str, open: float, high: float, low: float, close: float, volume: float
    ) -> str:
        ...

    def upsert_kline_timestamped(
        self,
        timestamp: int,
        date: str,
        open: float,
        high: float,
        low: float,
        close: float,
        volume: float,
    ) -> str:
        ...

    def upsert_klines(
        self,
        updates: List[Tuple[str, float, float, float, float, float]],
    ) -> List[str]:
        ...

    def set_lod_policy(self, level: str = "auto") -> None:
        ...

    def set_replay_window(
        self,
        window: int = 200,
        cursor: Optional[int] = ...,
        pixel_width: int = 1200,
        pixel_height: int = 600,
        overscan_bars: int = 0,
    ) -> Tuple[int, int]:
        ...

    def replay_next(self) -> Optional[Tuple[int, int]]:
        ...

    def set_layer_visible(self, layer: str, visible: bool) -> None:
        ...

    def add_ma(self, periods: List[int]) -> None:
        ...

    def add_ema(self, periods: List[int]) -> None:
        ...

    def add_boll(self, period: int = 20, nb_dev: float = 2.0) -> None:
        ...

    def add_macd(self, fast: int = 12, slow: int = 26, signal: int = 9) -> None:
        ...

    def add_rsi(self, period: int = 14) -> None:
        ...

    def add_kdj(self, fast_k: int = 9, slow_k: int = 3, slow_d: int = 3) -> None:
        ...

    def add_sar(self, acceleration: float = 0.02, maximum: float = 0.2) -> None:
        ...

    def add_custom_indicator(self, name: str, values: ArrayLike) -> None:
        ...

    def set_custom_indicator_series(self, name: str, values: ArrayLike) -> None:
        """Replace or register an aligned custom indicator series."""
        ...

    def add_event_marker(
        self,
        index: int,
        label: str,
        value: Optional[float] = ...,
        color: str = "#f59e0b",
        priority: int = 30,
    ) -> None:
        ...

    def set_interaction(
        self,
        enabled: bool = True,
        show_crosshair: bool = True,
        show_data_window: bool = True,
        enable_pan_zoom: bool = True,
        enable_keyboard: bool = True,
    ) -> None:
        ...

    def add_chan(
        self,
        min_stroke_bars: int = 6,
        show_labels: bool = False,
        variant: str = "standard",
        stroke_policy: str = "configurable",
        center_policy: str = "dynamic",
        signal_min_strength: float = 0.0,
        show_multi_timeframe_annotations: bool = False,
    ) -> None:
        ...

    def add_chan_multi(self, factors: Optional[List[int]] = ..., variant: str = "standard") -> None:
        ...

    def set_chan_thresholds(
        self,
        min_stroke_change_ratio: float,
        min_fractal_range_ratio: float,
        signal_min_strength: float,
        center_break_ratio: float,
    ) -> None:
        ...

    def save_as_svg(self, path: str) -> None:
        ...

    def save_as_html(self, path: str) -> None:
        ...

    def save_as_canvas_html(self, path: str) -> None:
        ...

    def save_as_webgl_html(self, path: str) -> None:
        ...

    def save_as_webgpu_html(self, path: str) -> None:
        ...

    def to_svg_string(self) -> str:
        ...

    def to_canvas_html(self) -> str:
        ...

    def to_webgl_html(self) -> str:
        ...

    def to_webgpu_html(self) -> str:
        ...

class KlineData:
    """Validated OHLCV container with optional Unix-second timestamps."""

    def __init__(
        self,
        dates: List[str],
        opens: ArrayLike,
        highs: ArrayLike,
        lows: ArrayLike,
        closes: ArrayLike,
        volumes: ArrayLike,
        timestamps: Optional[List[int]] = ...,
    ) -> None:
        ...

    def __len__(self) -> int:
        ...

    def validate(self) -> bool:
        ...

    def validate_ohlcv(self) -> bool:
        ...

    def validation_errors(self) -> List[str]:
        ...

    def set_timestamps(self, timestamps: List[int]) -> None:
        ...

    def push(
        self, date: str, open: float, high: float, low: float, close: float, volume: float
    ) -> None:
        ...

    def push_timestamped(
        self,
        timestamp: int,
        date: str,
        open: float,
        high: float,
        low: float,
        close: float,
        volume: float,
    ) -> None:
        ...

    @staticmethod
    def from_json(json_str: str) -> "KlineData":
        ...

    @staticmethod
    def from_csv(csv_str: str) -> "KlineData":
        ...

    @property
    def dates(self) -> List[str]:
        ...

    @property
    def opens(self) -> List[float]:
        ...

    @property
    def highs(self) -> List[float]:
        ...

    @property
    def lows(self) -> List[float]:
        ...

    @property
    def closes(self) -> List[float]:
        ...

    @property
    def volumes(self) -> List[float]:
        ...

    @property
    def timestamps(self) -> List[int]:
        ...

# ============================================================================
# Streaming Indicators
# ============================================================================

class MACDResult:
    """Result of a :class:`StreamingMACD` / :class:`StreamingMACDEXT` update.

    Not iterable: read the ``macd`` / ``signal`` / ``histogram`` fields.
    """

    macd: float
    signal: float
    histogram: float

class StreamingSMA:
    """Streaming Simple Moving Average."""

    def __init__(self, period: int) -> None: ...
    def update(self, value: float) -> float: ...
    def update_batch(self, values: Sequence[float]) -> List[float]: ...
    def is_ready(self) -> bool: ...
    def count(self) -> int: ...
    def reset(self) -> None: ...
    def save_state(self) -> bytes: ...
    @staticmethod
    def restore_state(state: bytes) -> "StreamingSMA": ...

class StreamingEMA:
    """Streaming Exponential Moving Average."""

    def __init__(self, period: int) -> None: ...
    def update(self, value: float) -> float: ...
    def update_batch(self, values: Sequence[float]) -> List[float]: ...
    def is_ready(self) -> bool: ...
    def count(self) -> int: ...
    def reset(self) -> None: ...
    def save_state(self) -> bytes: ...
    @staticmethod
    def restore_state(state: bytes) -> "StreamingEMA": ...

class StreamingRSI:
    """Streaming Relative Strength Index."""

    def __init__(self, period: int) -> None: ...
    def update(self, value: float) -> float: ...
    def update_batch(self, values: Sequence[float]) -> List[float]: ...
    def is_ready(self) -> bool: ...
    def count(self) -> int: ...
    def reset(self) -> None: ...
    def save_state(self) -> bytes: ...
    @staticmethod
    def restore_state(state: bytes) -> "StreamingRSI": ...

class StreamingMACD:
    """Streaming MACD. Returns :class:`MACDResult`; no state persistence."""

    def __init__(
        self,
        fast_period: int = 12,
        slow_period: int = 26,
        signal_period: int = 9,
    ) -> None: ...
    def update(self, value: float) -> MACDResult: ...
    def update_batch(self, values: Sequence[float]) -> List[MACDResult]: ...
    def is_ready(self) -> bool: ...
    def count(self) -> int: ...
    def reset(self) -> None: ...

class StreamingMACDEXT:
    """Streaming MACD with configurable scalar MA types."""

    def __init__(
        self,
        fast_period: int = 12,
        slow_period: int = 26,
        signal_period: int = 9,
        fast_ma: str = "ema",
        slow_ma: str = "ema",
        signal_ma: str = "ema",
    ) -> None: ...
    def update(self, value: float) -> MACDResult: ...
    def update_batch(self, values: Sequence[float]) -> List[MACDResult]: ...
    def is_ready(self) -> bool: ...
    def count(self) -> int: ...
    def reset(self) -> None: ...

class StreamingATR:
    """Streaming Average True Range. Three positional inputs per update."""

    def __init__(self, period: int) -> None: ...
    def update(self, high: float, low: float, close: float) -> float: ...
    def update_batch(
        self, high: Sequence[float], low: Sequence[float], close: Sequence[float]
    ) -> List[float]: ...
    def is_ready(self) -> bool: ...
    def count(self) -> int: ...
    def reset(self) -> None: ...

# ============================================================================
# Exceptions
# ============================================================================

class FinkitError(Exception):
    """Base exception for finkit errors."""
    ...

class InsufficientDataError(FinkitError):
    """Raised when there is insufficient data for the calculation."""
    ...

class InvalidParameterError(FinkitError):
    """Raised when an invalid parameter is provided."""
    ...

class IndicatorNotFoundError(FinkitError):
    """Raised when an indicator is not found."""
    ...

# ============================================================================
# Candlestick patterns
# ============================================================================

def cdl_doji(
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    doji_pct: float = 0.1,
) -> List[int]:
    """Doji detector: 100 bullish, -100 bearish, 0 none."""
    ...

def cdl_engulfing(
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
) -> List[int]:
    """Engulfing pattern detector."""
    ...

def cdl_hammer(
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
) -> List[int]:
    """Hammer pattern detector."""
    ...

# ============================================================================
# Chart patterns
# ============================================================================

def detect_double_top(
    high: ArrayLike, lookback: int = 20, tolerance: float = 0.03
) -> List[int]:
    """Indices where a double top is detected."""
    ...

def detect_double_bottom(
    low: ArrayLike, lookback: int = 20, tolerance: float = 0.03
) -> List[int]:
    """Indices where a double bottom is detected."""
    ...

def detect_head_shoulders(
    high: ArrayLike, min_bars: int = 5, head_ratio: float = 1.1
) -> List[int]:
    """Indices where a head-and-shoulders top is detected."""
    ...

# ============================================================================
# Chart constructions
# ============================================================================

def darvas_box(
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    lookback: int = 5,
    confirmation: int = 3,
) -> Tuple[Array1D, Array1D, Array1D_INT]:
    """Darvas box. Returns (box_top, box_bottom, signal); signal is 1 / -1 / 0."""
    ...

def renko(
    high: ArrayLike, low: ArrayLike, box_size: float
) -> Tuple[Array1D, Array1D_INT]:
    """Renko bricks. Returns (bricks, direction); direction is 1 / -1 / 0."""
    ...

def kagi(close: ArrayLike, reversal: float) -> Tuple[Array1D, Array1D_INT]:
    """Kagi line. Returns (kagi, direction); direction is 1 / -1 / 0."""
    ...

def point_and_figure(
    high: ArrayLike, low: ArrayLike, box_size: float, reversal: int
) -> Tuple[Array1D, Array1D_INT, Array1D_INT]:
    """Point & Figure. Returns (pnf, column_type, new_column)."""
    ...

def three_line_break(close: ArrayLike, lines: int) -> Tuple[Array1D, Array1D_INT]:
    """Three Line Break. Returns (line, direction); direction is 1 / -1 / 0."""
    ...

def williams_alligator(close: ArrayLike) -> Tuple[Array1D, Array1D, Array1D]:
    """Williams Alligator. Returns (jaw, teeth, lips)."""
    ...

def heikin_ashi(
    open: ArrayLike, high: ArrayLike, low: ArrayLike, close: ArrayLike
) -> Tuple[Array1D, Array1D, Array1D, Array1D]:
    """Heikin-Ashi. Returns (ha_open, ha_high, ha_low, ha_close)."""
    ...

# ============================================================================
# Chanlun analysis
# ============================================================================

def chan_analyze(
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
    min_stroke_bars: int = 6,
    variant: str = "standard",
    fractal_policy: str = "strict",
    stroke_policy: str = "configurable",
    center_policy: str = "dynamic",
    min_stroke_change_ratio: float = 0.0,
    min_fractal_range_ratio: float = 0.0,
    signal_min_strength: float = 0.0,
    center_break_ratio: float = 0.0,
) -> Dict[str, Any]:
    """Chanlun structures as a dict with `strokes`, `centers` and `signals`."""
    ...

def chan_analyze_multi(
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
    factors: Optional[Sequence[int]] = ...,
    auto_levels: int = 3,
    min_frame_bars: int = 20,
    min_stroke_bars: int = 6,
    variant: str = "standard",
) -> Dict[str, Any]:
    """Analyze automatically selected or explicitly supplied Chanlun timeframes."""
    ...

def chan_analyze_multi_timestamps(
    timestamps: ArrayLike,
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
    durations_seconds: Optional[Sequence[int]] = ...,
    min_stroke_bars: int = 6,
    variant: str = "standard",
    origin_seconds: int = 0,
) -> Dict[str, Any]:
    """Multi-timeframe Chanlun structures from Unix-second timestamps."""
    ...

def chan_analyze_multi_timestamps_calendar(
    timestamps: ArrayLike,
    open: ArrayLike,
    high: ArrayLike,
    low: ArrayLike,
    close: ArrayLike,
    volume: ArrayLike,
    market: str = "a_share",
    durations_seconds: Optional[Sequence[int]] = ...,
    timezone: Optional[str] = ...,
    holidays: Optional[List[str]] = ...,
    sessions: Optional[List[Tuple[int, int]]] = ...,
    special_sessions: Optional[List[Tuple[str, List[Tuple[int, int]]]]] = ...,
    min_stroke_bars: int = 6,
    variant: str = "standard",
) -> Dict[str, Any]:
    """Timestamped Chanlun structures with an exchange calendar and timezone."""
    ...

# ============================================================================
# Batch compatibility
# ============================================================================

def bbands(
    real: ArrayLike,
    timeperiod: int = 5,
    nbdevup: float = 2.0,
    nbdevdn: float = 2.0,
    matype: int = 0,
) -> Tuple[Array1D, Array1D, Array1D]:
    """Bollinger Bands, returned as ``(upper, middle, lower)``."""
    ...

def compute_indicators(
    close: ArrayLike,
    requests: Sequence[Tuple[str, Sequence[float]]],
    open: Optional[ArrayLike] = ...,
    high: Optional[ArrayLike] = ...,
    low: Optional[ArrayLike] = ...,
    volume: Optional[ArrayLike] = ...,
    secondary: Optional[ArrayLike] = ...,
    talib_compat: bool = False,
) -> Dict[str, Any]:
    """Batch indicator evaluation keyed by request name.

    Set ``talib_compat=True`` for TA-Lib lookback/NaN conventions.
    """
    ...

# ============================================================================
# Formula templates
# ============================================================================

def formula_get_template(name: str) -> Dict[str, Any]:
    """One template as ``{name, category, description, formula, parameters}``.

    Raises ``ValueError`` when the key is unknown.
    """
    ...

def formula_search_templates(keyword: str) -> List[Dict[str, Any]]:
    """Templates matching ``keyword`` in name, description or category."""
    ...

def formula_list_categories() -> List[Dict[str, Any]]:
    """``[{category, count}]`` for every template category."""
    ...

# ============================================================================
# Built-in feature sets
# ============================================================================

class FeatureSet:
    """One named Qlib feature set (Alpha158 or Alpha360)."""

    @property
    def name(self) -> str: ...

    def __len__(self) -> int:
        """Number of output feature columns."""
        ...

    def names(self) -> List[str]:
        """Feature names in stable output order."""
        ...

    def evaluate(
        self,
        open: Array1D,
        high: Array1D,
        low: Array1D,
        close: Array1D,
        vwap: Array1D,
        volume: Array1D,
    ) -> NDArray[np.floating]:
        """Return a `(time, features)` matrix for aligned OHLCV/VWAP arrays."""
        ...

def feature_set(name: str) -> FeatureSet:
    """Load a built-in feature set by name (``alpha158`` or ``alpha360``)."""
    ...

def available_feature_sets() -> List[str]:
    """Names accepted by :func:`feature_set`."""
    ...

# ============================================================================
# Factor library
# ============================================================================

class FactorLibrary:
    """One built-in factor library.

    Supports ``len()`` and ``in``. It is deliberately **not** iterable and
    **not** subscriptable: enumerate it with :meth:`names`.
    """

    @property
    def name(self) -> str:
        """The library's own name (for example, ``alpha158`` or ``gtja_alpha191``)."""
        ...

    def __len__(self) -> int:
        """Number of factors in the library."""
        ...

    def __contains__(self, name: str) -> bool:
        """Whether ``name`` is a factor in this library."""
        ...

    def names(self) -> List[str]:
        """Factor names, ascending."""
        ...

    def single_series_names(self) -> List[str]:
        """Names that can be evaluated from aligned one-dimensional series."""
        ...

    def panel_only_names(self) -> List[str]:
        """Names that require cross-sectional or dollar-volume panel inputs."""
        ...

    def describe(self, name: str) -> Dict[str, Any]:
        """Metadata for one factor, without evaluating it."""
        ...

    def expression(self, name: str) -> str:
        """The expression a factor was compiled from, verbatim."""
        ...

    def direction(self, name: str) -> str:
        """Preferred ranking direction as a string."""
        ...

    def dependencies(self, name: str) -> List[str]:
        """External series a factor reads, in the spelling ``evaluate`` accepts."""
        ...

    def missing_series_inputs(self, supplied_fields: List[str]) -> Dict[str, List[str]]:
        """Missing direct inputs by single-series factor; panel-only factors are excluded."""
        ...

    def evaluate(self, name: str, *args: Any, **kwargs: Any) -> Any:
        """Evaluate one factor over the supplied series."""
        ...

    def evaluate_all(self, *args: Any, **kwargs: Any) -> Dict[str, Any]:
        """Evaluate every single-series factor; raise with a complete missing-input report."""
        ...

    def evaluate_available(self, *args: Any, **kwargs: Any) -> Dict[str, Any]:
        """Evaluate only single-series factors supported by these inputs; this can be partial."""
        ...

    def evaluate_panel(
        self,
        name: str,
        timestamps: List[int],
        symbols: List[str],
        fields: Dict[str, NDArray[np.floating]],
    ) -> NDArray[np.floating]:
        """Evaluate one factor over aligned ``(time, symbols)`` field matrices."""
        ...

    def evaluate_panel_all(
        self,
        timestamps: List[int],
        symbols: List[str],
        fields: Dict[str, NDArray[np.floating]],
    ) -> Dict[str, NDArray[np.floating]]:
        """Evaluate every factor over an aligned panel."""
        ...

def factor_library(name: str) -> FactorLibrary:
    """Load a built-in factor library by name.

    ``name`` must be one of the names returned by
    ``available_factor_libraries()``; anything else raises ``ValueError``.
    """
    ...

def available_factor_libraries() -> List[str]:
    """List names accepted by ``factor_library``."""
    ...

class FactorModel:
    """A portfolio factor-return model for estimating asset exposures."""
    @property
    def name(self) -> str: ...
    @property
    def required_factors(self) -> List[str]: ...
    def describe(self) -> Dict[str, Any]: ...
    def fit(
        self,
        asset_excess_returns: Array1D,
        factor_returns: Dict[str, Array1D],
    ) -> Dict[str, Any]: ...

def factor_model(name: str) -> FactorModel:
    """Get a Fama-French, Carhart, q/q5, CH3/CH4, Pastor-Stambaugh, Stambaugh-Yuan, or Fung-Hsieh model."""
    ...

def available_factor_models() -> List[str]:
    """List canonical portfolio factor-return model names."""
    ...

def factor_model_catalog() -> List[Dict[str, Any]]:
    """List factor model metadata, ordered factors, and sources."""
    ...

def factor_catalog() -> Dict[str, Any]:
    """List installed feature sets, factor libraries, models, and data adapters."""
    ...

def fit_factor_exposures(
    asset_excess_returns: Array1D,
    factor_returns: Dict[str, Array1D],
) -> Dict[str, Any]:
    """Fit OLS exposures for caller-defined or user-licensed factor series."""
    ...

def factor_library_from_expressions(
    name: str,
    expressions: Dict[str, str],
) -> FactorLibrary:
    """Compile a caller-supplied factor mapping into an in-memory library.

    The expressions are not added to the built-in catalog or package. Use
    ``evaluate_panel`` or ``evaluate_panel_all`` for custom panel inputs.
    """
    ...

def evaluate_panel_formula(
    expression: str,
    timestamps: List[int],
    symbols: List[str],
    fields: Dict[str, NDArray[np.floating]],
) -> NDArray[np.floating]:
    """Evaluate a formula on aligned ``(time, symbols)`` float matrices."""
    ...

# ============================================================================
# Formula component registry
# ============================================================================

class FormulaRegistry:
    """Mutable registry of expression-only formula components."""

    def __init__(self) -> None: ...

    def register(self, name: str, parameters: List[str], source: str) -> None:
        """Register ``source`` (for example ``MA(X, N) + EMA(X, N)``) under ``name``."""
        ...

    def unregister(self, name: str) -> bool:
        """Remove one component; returns whether it existed."""
        ...

    def names(self) -> List[str]:
        """Every registered component name."""
        ...

    def compile(self, source: str) -> CompiledFormula:
        """Compile ``source`` against this registry's components."""
        ...

# ============================================================================
# Accessor Registration
# ============================================================================

def register_accessor() -> None:
    """Register the pandas DataFrame accessor (df.ta)."""
    ...

# ============================================================================
# Module Exports
# ============================================================================

# The runtime computes __all__ from the native module. Declaring a frozen
# list here would rot silently (it previously listed 170 names while the
# runtime exported 449, and included two that did not exist at all).
__all__: List[str]
