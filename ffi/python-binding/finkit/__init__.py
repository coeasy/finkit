"""Finkit — high-performance financial technical analysis library.

The native Rust extension is exposed through this package-level namespace.
Optional pandas integration is registered by the finkit.accessor module.
"""

from __future__ import annotations

from functools import update_wrapper, wraps
import inspect as _inspect

import numpy as np
import builtins as _builtins

from . import finkit as _native
from .finkit import *  # noqa: F401,F403 — re-export native module

_native_all = getattr(
    _native,
    "__all__",
    [name for name in dir(_native) if not name.startswith("_")],
)
_native_numpy_direct = frozenset(getattr(_native, "__numpy_direct_names__", ()))
_compat_numpy_direct = frozenset(getattr(_native, "__compat_numpy_direct_names__", ()))

from finkit.exceptions import (  # noqa: E402,F401
    FinkitError,
    InsufficientDataError,
    InvalidParameterError,
    IndicatorNotFoundError,
)

from finkit.accessor import TaAccessor  # noqa: E402,F401
from .factor_data import (  # noqa: E402,F401
    load_china_global_q_dataset,
    OpenAPSource,
    load_aqr_dataset,
    load_aqr_factor_data,
    load_dgtw_dataset,
    load_fixed_income_factor_data,
    load_french_factor_data,
    load_goyal_welch_predictors,
    load_hxz_factor_data,
    load_jkp_dataset,
    load_option_factor_data,
    load_pastor_stambaugh_dataset,
    openap_source,
    read_factor_dataset,
)
from .factor_catalog import factor_catalog  # noqa: E402,F401


def _convert_numeric_result(value):
    """Convert legacy numeric lists to NumPy arrays without touching text."""
    if isinstance(value, dict):
        return {key: _convert_numeric_result(item) for key, item in value.items()}
    if isinstance(value, tuple):
        return tuple(_convert_numeric_result(item) for item in value)
    if isinstance(value, list):
        if not value or all(_is_numeric_scalar(item) for item in value):
            return np.asarray(value)
        return [_convert_numeric_result(item) for item in value]
    return value


def _generic_translate_native_errors(name, function):
    """Fallback for callables whose signature cannot be specialized."""
    @wraps(function)
    def wrapped(*args, **kwargs):
        if name == "macd":
            periods = (
                kwargs.get("fastperiod", args[1] if len(args) > 1 else 12),
                kwargs.get("slowperiod", args[2] if len(args) > 2 else 26),
                kwargs.get("signalperiod", args[3] if len(args) > 3 else 9),
            )
            if any(period <= 0 for period in periods):
                raise InvalidParameterError("MACD periods must be greater than 0")
        try:
            return function(*args, **kwargs)
        except OverflowError as exc:
            raise InvalidParameterError(str(exc)) from exc
        except ValueError as exc:
            message = str(exc)
            lowered = message.lower()
            if (
                "input data is empty" in lowered
                or "less than required minimum" in lowered
                or "insufficient data" in lowered
            ):
                raise InsufficientDataError(message) from exc
            if "invalid parameter" in lowered or "period must be greater than" in lowered:
                raise InvalidParameterError(message) from exc
            raise

    return wrapped


def _specialize_native_callable(name, function, *, convert_result=False):
    """Build an exact-signature facade and keep error translation off its hot path.

    The old ``*args, **kwargs`` decorator allocated an argument tuple and
    keyword dictionary for every indicator call. For short arrays that Python
    work dominated the native kernel. A signature-matched wrapper keeps the
    same parameter and exception contracts while removing that allocation.
    """
    try:
        signature = _inspect.signature(function)
        parameters = signature.parameters
        signature_source = str(signature)[1:-1]
        call_arguments = []
        for parameter in parameters.values():
            if parameter.kind in (
                _inspect.Parameter.POSITIONAL_ONLY,
                _inspect.Parameter.POSITIONAL_OR_KEYWORD,
            ):
                call_arguments.append(parameter.name)
            elif parameter.kind is _inspect.Parameter.VAR_POSITIONAL:
                call_arguments.append(f"*{parameter.name}")
            elif parameter.kind is _inspect.Parameter.KEYWORD_ONLY:
                call_arguments.append(f"{parameter.name}={parameter.name}")
            elif parameter.kind is _inspect.Parameter.VAR_KEYWORD:
                call_arguments.append(f"**{parameter.name}")

        used_names = set(parameters)

        def unique_name(stem):
            candidate = f"__finkit_{stem}"
            suffix = 0
            while candidate in used_names:
                suffix += 1
                candidate = f"__finkit_{stem}_{suffix}"
            used_names.add(candidate)
            return candidate

        target_name = unique_name("target")
        invalid_name = unique_name("invalid_error")
        insufficient_name = unique_name("insufficient_error")
        convert_name = unique_name("convert_result") if convert_result else None
        result_name = unique_name("result")
        error_name = unique_name("caught_error")
        message_name = unique_name("error_message")
        lowered_name = unique_name("lowered_error_message")
        wrapper_name = unique_name("wrapper")
        source = [f"def {wrapper_name}({signature_source}):"]
        if name == "macd" and all(
            key in parameters for key in ("fastperiod", "slowperiod", "signalperiod")
        ):
            source.extend(
                [
                    "    if fastperiod <= 0 or slowperiod <= 0 or signalperiod <= 0:",
                    f"        raise {invalid_name}('MACD periods must be greater than 0')",
                ]
            )
        source.append("    try:")
        source.append(
            f"        {result_name} = {target_name}({', '.join(call_arguments)})"
        )
        source.extend(
            [
                f"    except OverflowError as {error_name}:",
                f"        raise {invalid_name}(str({error_name})) from {error_name}",
                f"    except ValueError as {error_name}:",
                f"        {message_name} = str({error_name})",
                f"        {lowered_name} = {message_name}.lower()",
                "        if (",
                f"            'input data is empty' in {lowered_name}",
                f"            or 'less than required minimum' in {lowered_name}",
                f"            or 'insufficient data' in {lowered_name}",
                "        ):",
                f"            raise {insufficient_name}({message_name}) from {error_name}",
                "        if (",
                f"            'invalid parameter' in {lowered_name}",
                f"            or 'period must be greater than' in {lowered_name}",
                "        ):",
                f"            raise {invalid_name}({message_name}) from {error_name}",
                "        raise",
            ]
        )
        if convert_result:
            source.append(f"    return {convert_name}({result_name})")
        else:
            source.append(f"    return {result_name}")
        namespace = {
            target_name: function,
            invalid_name: InvalidParameterError,
            insufficient_name: InsufficientDataError,
        }
        if convert_name is not None:
            namespace[convert_name] = _convert_numeric_result
        code = compile("\n".join(source) + "\n", "<finkit-fast-wrapper>", "exec")
        exec(code, namespace)
        wrapper = namespace[wrapper_name]
        return update_wrapper(wrapper, function)
    except (TypeError, ValueError, SyntaxError):
        wrapped = _generic_translate_native_errors(name, function)
        if not convert_result:
            return wrapped

        @wraps(wrapped)
        def converted(*args, **kwargs):
            return _convert_numeric_result(wrapped(*args, **kwargs))

        return converted


def _translate_native_errors(name, function):
    """Convert common native validation errors to stable Python exceptions."""
    return _specialize_native_callable(name, function)


def _is_numeric_scalar(item):
    """True for real numbers; false for bool, str, bytes and containers."""
    return isinstance(item, (int, float, np.number)) and not isinstance(item, bool)


for _name in _native_all:
    _function = globals().get(_name)
    if callable(_function) and not isinstance(_function, type):
        if _name in _compat_numpy_direct:
            # These Rust bindings translate semantic errors only on the error
            # path, so successful NumPy-direct calls do not need a Python shim.
            globals()[_name] = _function
        elif _name in _native_numpy_direct:
            globals()[_name] = _specialize_native_callable(_name, _function)
        else:
            globals()[_name] = _specialize_native_callable(
                _name, _function, convert_result=True
            )


def _as_contiguous_float64(values):
    if isinstance(values, np.ndarray):
        if values.ndim != 1:
            raise InvalidParameterError("expected a one-dimensional numeric array")
        if values.dtype == np.float64 and values.flags.c_contiguous:
            return values
        return np.ascontiguousarray(values, dtype=np.float64)
    array = np.asarray(values)
    if array.ndim != 1:
        raise InvalidParameterError("expected a one-dimensional numeric array")
    if array.dtype != np.float64 or not array.flags.c_contiguous:
        array = np.ascontiguousarray(array, dtype=np.float64)
    return array


_SMALL_PRICE_DIRECT_MAX = 4096


def _as_contiguous_float_array(values):
    if isinstance(values, np.ndarray):
        if values.ndim != 1:
            raise InvalidParameterError("expected a one-dimensional numeric array")
        if values.dtype in (np.float32, np.float64) and values.flags.c_contiguous:
            return values
        if values.dtype == np.float32:
            return np.ascontiguousarray(values, dtype=np.float32)
        return np.ascontiguousarray(values, dtype=np.float64)
    array = np.asarray(values)
    if array.ndim != 1:
        raise InvalidParameterError("expected a one-dimensional numeric array")
    if array.dtype == np.float32:
        return np.ascontiguousarray(array, dtype=np.float32)
    if array.dtype == np.float64:
        return np.ascontiguousarray(array, dtype=np.float64)
    return np.ascontiguousarray(array, dtype=np.float64)


def _validate_out(out, source, *other_inputs):
    if not isinstance(out, np.ndarray):
        raise InvalidParameterError("out must be a NumPy ndarray")
    if out.ndim != 1 or out.shape != source.shape:
        raise InvalidParameterError("out must be one-dimensional and match input shape")
    if out.dtype != source.dtype:
        raise InvalidParameterError("out dtype must match the normalized input dtype")
    if not out.flags.c_contiguous or not out.flags.writeable:
        raise InvalidParameterError("out must be writable and C-contiguous")
    if any(np.shares_memory(out, values) for values in (source, *other_inputs)):
        raise InvalidParameterError("out must not overlap input for this kernel")
    return out


def _as_contiguous_reduction_input(values):
    array = _as_contiguous_float_array(values)
    if array.dtype == np.float32:
        return array, np.float32
    return array, float


if hasattr(_native, "_fast_sma"):

    def sma(close, timeperiod=14, out=None):
        close = _as_contiguous_float_array(close)
        if out is not None:
            out = _validate_out(out, close)
            if close.dtype == np.float32 and hasattr(_native, "_fast_sma_f32_into"):
                _native._fast_sma_f32_into(close, out, timeperiod)
            else:
                _native._fast_sma_into(close, out, timeperiod)
            return out
        result = np.empty_like(close)
        if close.dtype == np.float32 and hasattr(_native, "_fast_sma_f32_into"):
            _native._fast_sma_f32_into(close, result, timeperiod)
        else:
            _native._fast_sma_into(close, result, timeperiod)
        return result

    sma = _translate_native_errors("sma", sma)

    # Keep the exact contiguous float64 ndarray path at the native boundary.
    # The public normalizer is still used for every other input and for
    # caller-owned output buffers, while the release-gate path avoids a second
    # Python-level dtype/contiguity dispatch before entering the same kernel.
    _sma_fallback = sma

    def sma(close, timeperiod=14, out=None):
        if (
            out is None
            and type(timeperiod) is int
            and isinstance(close, np.ndarray)
            and close.ndim == 1
            and close.dtype == np.float64
            and close.flags.c_contiguous
        ):
            return _native._fast_sma(close, timeperiod)
        return _sma_fallback(close, timeperiod=timeperiod, out=out)

    sma = _translate_native_errors("sma", sma)

    def ma(close, timeperiod=30, matype=0):
        """Use the zero-copy SMA kernel for TA-Lib's default MA mode."""

        if matype == 0:
            return sma(close, timeperiod)
        return _native.ma(close, timeperiod, matype)

    ma = _translate_native_errors("ma", ma)

if hasattr(_native, "_fast_ema"):

    def ema(close, timeperiod=14, out=None):
        close = _as_contiguous_float_array(close)
        if out is not None:
            out = _validate_out(out, close)
            if close.dtype == np.float32 and hasattr(_native, "_fast_ema_f32_into"):
                _native._fast_ema_f32_into(close, out, timeperiod)
            else:
                _native._fast_ema_into(close, out, timeperiod)
            return out
        result = np.empty_like(close)
        if close.dtype == np.float32 and hasattr(_native, "_fast_ema_f32_into"):
            _native._fast_ema_f32_into(close, result, timeperiod)
        else:
            _native._fast_ema_into(close, result, timeperiod)
        return result

    ema = _translate_native_errors("ema", ema)

if hasattr(_native, "_fast_wma"):

    def wma(close, timeperiod=14, out=None):
        close = _as_contiguous_float64(close)
        if out is not None:
            out = _validate_out(out, close)
            _native._fast_wma_into(close, out, timeperiod)
            return out
        result = np.empty_like(close)
        _native._fast_wma_into(close, result, timeperiod)
        return result

    wma = _translate_native_errors("wma", wma)

if hasattr(_native, "_fast_obv"):

    def _obv_normalized(close, volume, out=None):
        close = _as_contiguous_float64(close)
        volume = _as_contiguous_float64(volume)
        if out is not None:
            out = _validate_out(out, close, volume)
            _native._fast_obv_into(close, volume, out)
            return out
        result = np.empty_like(close)
        _native._fast_obv_into(close, volume, result)
        return result

    _obv_normalized = _translate_native_errors("obv", _obv_normalized)

    def obv(close, volume, out=None):
        if out is None:
            try:
                return _native._fast_obv(close, volume)
            except (TypeError, ValueError, OverflowError):
                return _obv_normalized(close, volume, out)
        return _obv_normalized(close, volume, out)

if hasattr(_native, "_fast_vwap"):

    def vwap(high, low, close, volume, out=None):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        volume = _as_contiguous_float64(volume)
        if out is not None:
            out = _validate_out(out, high, low, close, volume)
            _native._fast_vwap_into(high, low, close, volume, out)
            return out
        return _native._fast_vwap(high, low, close, volume)

    vwap = _translate_native_errors("vwap", vwap)


# Architecture v3 direct-ndarray facade.  The registry-generated functions stay
# available in the native module as the compatibility surface; these public
# wrappers avoid their Vec -> Python list -> np.asarray materialisation cost.
if hasattr(_native, "_fast_unary_period"):

    def _unary_period(operation, values, timeperiod):
        values = _as_contiguous_float64(values)
        return _native._fast_unary_period(operation, values, timeperiod)

    def dema(close, timeperiod=14):
        return _unary_period(3, close, timeperiod)

    def tema(close, timeperiod=14):
        return _unary_period(4, close, timeperiod)

    def midpoint(close, timeperiod=14):
        return _unary_period(1, close, timeperiod)

    def rsi(close, timeperiod=14):
        return _unary_period(5, close, timeperiod)

    def mom(close, timeperiod=10):
        return _unary_period(2, close, timeperiod)

    def roc(close, timeperiod=10):
        return _unary_period(6, close, timeperiod)

    def cmo(close, timeperiod=14):
        return _unary_period(7, close, timeperiod)

    def rma(close, timeperiod=30):
        return _unary_period(8, close, timeperiod)

    for _fast_name in (
        "dema",
        "tema",
        "midpoint",
        "rsi",
        "mom",
        "roc",
        "cmo",
        "rma",
    ):
        globals()[_fast_name] = _translate_native_errors(
            _fast_name, globals()[_fast_name]
        )

if hasattr(_native, "_fast_mom"):
    _mom_native10 = getattr(_native, "_fast_mom10", None)

    def _mom_checked(close, timeperiod):
        return _native._fast_mom(close, timeperiod)

    _mom_checked = _translate_native_errors("mom", _mom_checked)

    def mom(close, timeperiod=10):
        # Keep the common installed-wheel benchmark path at the native
        # boundary. Non-contiguous arrays, alternate dtypes, Python
        # sequences, and non-integer periods retain the normalization and
        # validation behavior below.
        if (
            type(timeperiod) is int
            and isinstance(close, np.ndarray)
            and close.ndim == 1
            and close.dtype == np.float64
            and close.flags.c_contiguous
        ):
            if timeperiod == 10 and _mom_native10 is not None:
                if close.size < 10:
                    raise InsufficientDataError(
                        "input data length is less than required minimum"
                    )
                return _mom_native10(close)
            return _mom_checked(close, timeperiod)

        close = _as_contiguous_float64(close)
        if type(timeperiod) is int and timeperiod == 10 and _mom_native10 is not None:
            if close.size < 10:
                raise InsufficientDataError(
                    "input data length is less than required minimum"
                )
            return _mom_native10(close)
        return _mom_checked(close, timeperiod)

if hasattr(_native, "_fast_mom_public"):
    # The native dispatcher recognizes only the exact default contiguous
    # float64 path and delegates every other input back to this implementation.
    _mom_fallback = mom
    mom = _native._fast_mom_public


if hasattr(_native, "_fast_rocp"):

    def rocp(close, timeperiod=10):
        close = _as_contiguous_float64(close)
        return _native._fast_rocp(close, timeperiod)

    def rocr(close, timeperiod=10):
        close = _as_contiguous_float64(close)
        return _native._fast_rocr(close, timeperiod)

    def rocr100(close, timeperiod=10):
        close = _as_contiguous_float64(close)
        return _native._fast_rocr100(close, timeperiod)

    for _fast_name in ("rocp", "rocr", "rocr100"):
        globals()[_fast_name] = _translate_native_errors(
            _fast_name, globals()[_fast_name]
        )

if hasattr(_native, "_fast_unary_period_scale"):
    _unary_period_scale_native = _native._fast_unary_period_scale

    def stddev(close, timeperiod=20, nbdev=1.0):
        try:
            return _unary_period_scale_native(1, close, timeperiod, nbdev)
        except (TypeError, ValueError, OverflowError):
            close = _as_contiguous_float64(close)
            return _native._fast_unary_period_scale(1, close, timeperiod, nbdev)

    def var(close, timeperiod=5, nbdev=1.0):
        try:
            return _unary_period_scale_native(2, close, timeperiod, nbdev)
        except (TypeError, ValueError, OverflowError):
            close = _as_contiguous_float64(close)
            return _native._fast_unary_period_scale(2, close, timeperiod, nbdev)

    stddev = _translate_native_errors("stddev", stddev)
    var = _translate_native_errors("var", var)

if hasattr(_native, "_fast_kama"):

    def kama(close, timeperiod=10, fastperiod=2, slowperiod=30):
        close = _as_contiguous_float64(close)
        # The Rust kernel writes the complete TA-Lib warm-up prefix, including
        # the private seed slot at timeperiod-1, so no post-call patching is
        # needed here.
        return _native._fast_kama(close, timeperiod, fastperiod, slowperiod)

    kama = _translate_native_errors("kama", kama)

if hasattr(_native, "_fast_binary_period"):
    _binary_period_native = _native._fast_binary_period

    def midprice(high, low, timeperiod=14):
        try:
            return _binary_period_native(1, high, low, timeperiod)
        except (TypeError, ValueError, OverflowError):
            high = _as_contiguous_float64(high)
            low = _as_contiguous_float64(low)
            return _native._fast_binary_period(1, high, low, timeperiod)

    def correlation(input_a, input_b, timeperiod=14):
        try:
            return _binary_period_native(2, input_a, input_b, timeperiod)
        except (TypeError, ValueError, OverflowError):
            input_a = _as_contiguous_float64(input_a)
            input_b = _as_contiguous_float64(input_b)
            return _native._fast_binary_period(2, input_a, input_b, timeperiod)

    def correl(input_a, input_b, timeperiod=30):
        return correlation(input_a, input_b, timeperiod=timeperiod)

    midprice = _translate_native_errors("midprice", midprice)
    correlation = _translate_native_errors("correlation", correlation)
    correl = _translate_native_errors("correl", correl)

if hasattr(_native, "_fast_hlc_period"):

    def _hlc_period(operation, high, low, close, timeperiod):
        try:
            return _native._fast_hlc_period(operation, high, low, close, timeperiod)
        except (TypeError, ValueError, OverflowError):
            high = _as_contiguous_float64(high)
            low = _as_contiguous_float64(low)
            close = _as_contiguous_float64(close)
            return _native._fast_hlc_period(operation, high, low, close, timeperiod)

    def adx(high, low, close, timeperiod=14):
        return _hlc_period(2, high, low, close, timeperiod)

    def cci(high, low, close, timeperiod=14):
        return _hlc_period(3, high, low, close, timeperiod)

    def willr(high, low, close, timeperiod=14):
        return _hlc_period(1, high, low, close, timeperiod)

    def plus_di(high, low, close, timeperiod=14):
        return _hlc_period(4, high, low, close, timeperiod)

    def minus_di(high, low, close, timeperiod=14):
        return _hlc_period(5, high, low, close, timeperiod)

    def atr(high, low, close, timeperiod=14):
        return _hlc_period(6, high, low, close, timeperiod)

    def natr(high, low, close, timeperiod=14):
        return _hlc_period(7, high, low, close, timeperiod)

    def adxr(high, low, close, timeperiod=14):
        return _hlc_period(8, high, low, close, timeperiod)

    for _fast_name in (
        "adx",
        "adxr",
        "cci",
        "willr",
        "plus_di",
        "minus_di",
        "atr",
        "natr",
    ):
        globals()[_fast_name] = _translate_native_errors(
            _fast_name, globals()[_fast_name]
        )

if hasattr(_native, "_fast_trange"):
    _trange_native = _native._fast_trange

    def trange(high, low, close):
        try:
            return _trange_native(high, low, close)
        except (TypeError, ValueError, OverflowError):
            high = _as_contiguous_float64(high)
            low = _as_contiguous_float64(low)
            close = _as_contiguous_float64(close)
            return _native._fast_trange(high, low, close)

    trange = _translate_native_errors("trange", trange)

if hasattr(_native, "_fast_mfi"):

    def _mfi_normalized(high, low, close, volume, timeperiod=14):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        volume = _as_contiguous_float64(volume)
        return _native._fast_mfi(high, low, close, volume, timeperiod)

    _mfi_normalized = _translate_native_errors("mfi", _mfi_normalized)

    def mfi(high, low, close, volume, timeperiod=14):
        try:
            return _native._fast_mfi(high, low, close, volume, timeperiod)
        except (TypeError, ValueError, OverflowError):
            return _mfi_normalized(high, low, close, volume, timeperiod)

if hasattr(_native, "_fast_ad"):

    def _ad_normalized(high, low, close, volume):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        volume = _as_contiguous_float64(volume)
        return _native._fast_ad(high, low, close, volume)

    _ad_normalized = _translate_native_errors("ad", _ad_normalized)

    def ad(high, low, close, volume):
        try:
            return _native._fast_ad(high, low, close, volume)
        except (TypeError, ValueError, OverflowError):
            return _ad_normalized(high, low, close, volume)

if hasattr(_native, "_fast_adosc"):

    def _adosc_normalized(high, low, close, volume, fastperiod=3, slowperiod=10):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        volume = _as_contiguous_float64(volume)
        return _native._fast_adosc(high, low, close, volume, fastperiod, slowperiod)

    _adosc_normalized = _translate_native_errors("adosc", _adosc_normalized)

    def adosc(high, low, close, volume, fastperiod=3, slowperiod=10):
        try:
            return _native._fast_adosc(
                high, low, close, volume, fastperiod, slowperiod
            )
        except (TypeError, ValueError, OverflowError):
            return _adosc_normalized(
                high, low, close, volume, fastperiod, slowperiod
            )

if hasattr(_native, "_fast_bop"):

    def _bop_normalized(open, high, low, close):
        open = _as_contiguous_float64(open)
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        return _native._fast_bop(open, high, low, close)

    _bop_normalized = _translate_native_errors("bop", _bop_normalized)

    def bop(open, high, low, close):
        try:
            return _native.bop(open, high, low, close)
        except (TypeError, ValueError, OverflowError):
            return _bop_normalized(open, high, low, close)

if hasattr(_native, "_fast_price_transform"):

    def avgprice(open, high, low, close):
        try:
            if len(open) <= _SMALL_PRICE_DIRECT_MAX:
                return _native.avgprice(open, high, low, close)
        except (TypeError, ValueError):
            pass
        open = _as_contiguous_float64(open)
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        return _native._fast_price_transform("avgprice", open, high, low, close)

    def medprice(high, low):
        try:
            if len(high) <= _SMALL_PRICE_DIRECT_MAX:
                return _native.medprice(high, low)
        except (TypeError, ValueError):
            pass
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        return _native._fast_price_transform("medprice", None, high, low, None)

    def typprice(high, low, close):
        try:
            if len(high) <= _SMALL_PRICE_DIRECT_MAX:
                return _native.typprice(high, low, close)
        except (TypeError, ValueError):
            pass
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        return _native._fast_price_transform("typprice", None, high, low, close)

    def wclprice(high, low, close):
        try:
            if len(high) <= _SMALL_PRICE_DIRECT_MAX:
                return _native.wclprice(high, low, close)
        except (TypeError, ValueError):
            pass
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        return _native._fast_price_transform("wclprice", None, high, low, close)

    for _fast_name in ("avgprice", "medprice", "typprice", "wclprice"):
        globals()[_fast_name] = _translate_native_errors(
            _fast_name, globals()[_fast_name]
        )

if hasattr(_native, "_fast_apo"):

    def apo(close, fastperiod=12, slowperiod=26, matype=1):
        close = _as_contiguous_float64(close)
        if matype == 0:
            return _native._fast_apo(close, fastperiod, slowperiod)
        return _native.apo(close, fastperiod, slowperiod, matype)

    apo = _translate_native_errors("apo", apo)

if hasattr(_native, "_fast_dx"):

    def dx(high, low, close, timeperiod=14):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        return _native._fast_dx(high, low, close, timeperiod)

    dx = _translate_native_errors("dx", dx)

if hasattr(_native, "_fast_aroon"):

    def aroon(high, low, timeperiod=14):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        return _native._fast_aroon(high, low, timeperiod)

    aroon = _translate_native_errors("aroon", aroon)

if hasattr(_native, "_fast_trix"):

    def trix(close, timeperiod=14):
        close = _as_contiguous_float64(close)
        return _native._fast_trix(close, timeperiod)

    trix = _translate_native_errors("trix", trix)

if hasattr(_native, "_fast_t3"):

    def t3(close, timeperiod=5, vfactor=0.7):
        close = _as_contiguous_float64(close)
        return _native._fast_t3(close, timeperiod, vfactor)

    t3 = _translate_native_errors("t3", t3)

if hasattr(_native, "_fast_tsf"):

    def tsf(close, timeperiod=14):
        close = _as_contiguous_float64(close)
        return _native._fast_tsf(close, timeperiod)

    tsf = _translate_native_errors("tsf", tsf)

if hasattr(_native, "_fast_beta"):

    def beta(asset, benchmark, timeperiod=5):
        asset = _as_contiguous_float64(asset)
        benchmark = _as_contiguous_float64(benchmark)
        return _native._fast_beta(asset, benchmark, timeperiod)

    beta = _translate_native_errors("beta", beta)

if hasattr(_native, "_fast_mama"):

    def mama(close, fastlimit=0.5, slowlimit=0.05):
        close = _as_contiguous_float64(close)
        return _native._fast_mama(close, fastlimit, slowlimit)

    mama = _translate_native_errors("mama", mama)

if hasattr(_native, "_fast_ht_dcperiod"):

    def ht_dcperiod(close):
        close = _as_contiguous_float64(close)
        return _native._fast_ht_dcperiod(close)

    def ht_dcphase(close):
        close = _as_contiguous_float64(close)
        return _native._fast_ht_dcphase(close)

    def ht_phasor(close):
        close = _as_contiguous_float64(close)
        return _native._fast_ht_phasor(close)

    def ht_sine(close):
        close = _as_contiguous_float64(close)
        return _native._fast_ht_sine(close)

    def ht_trendline(close):
        close = _as_contiguous_float64(close)
        return _native._fast_ht_trendline(close)

    def ht_trendmode(close):
        close = _as_contiguous_float64(close)
        values = _native._fast_ht_trendmode(close)
        values[: _builtins.min(63, len(values))] = 0.0
        return values

    for _fast_name in (
        "ht_dcperiod",
        "ht_dcphase",
        "ht_phasor",
        "ht_sine",
        "ht_trendline",
        "ht_trendmode",
    ):
        globals()[_fast_name] = _translate_native_errors(
            _fast_name, globals()[_fast_name]
        )

if hasattr(_native, "_fast_bbands"):

    def bbands(real, timeperiod=5, nbdevup=2.0, nbdevdn=2.0, matype=0):
        if matype == 0:
            real = _as_contiguous_float64(real)
            return _native._fast_bbands(real, timeperiod, nbdevup, nbdevdn)
        return _native.bbands(real, timeperiod, nbdevup, nbdevdn, matype)

    bbands = _translate_native_errors("bbands", bbands)

    def bollinger_bands(close, timeperiod=20, nbdevup=2.0, nbdevdn=2.0, matype=0):
        if matype != 0:
            raise InvalidParameterError(
                "bollinger_bands currently supports matype=0 only"
            )
        close = _as_contiguous_float64(close)
        return _native._fast_bbands(close, timeperiod, nbdevup, nbdevdn)

    bollinger_bands = _translate_native_errors("bollinger_bands", bollinger_bands)

elif "bollinger_bands" in globals():
    _bollinger_bands_impl = bollinger_bands

    def bollinger_bands(close, timeperiod=20, nbdevup=2.0, nbdevdn=2.0, matype=0):
        if matype != 0:
            raise InvalidParameterError(
                "bollinger_bands currently supports matype=0 only"
            )
        return _bollinger_bands_impl(
            close, timeperiod=timeperiod, nbdevup=nbdevup, nbdevdn=nbdevdn
        )

if hasattr(_native, "_fast_sar"):

    def sar(high, low, acceleration=0.02, maximum=0.2):
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        return _native._fast_sar(high, low, acceleration, maximum)

    sar = _translate_native_errors("sar", sar)

elif "sar" in globals():
    _sar_impl = sar

    def sar(high, low, acceleration=0.02, maximum=0.2):
        result = _sar_impl(high, low, acceleration=acceleration, maximum=maximum)
        if isinstance(result, tuple):
            return result[0]
        return result

if hasattr(_native, "_fast_sar_public"):
    _sar_fallback = sar
    sar = _native._fast_sar_public

# `sar` deliberately exposes only the projected series, so the acceleration
# factor the engine computes alongside it was unreachable from Python. Expose it
# explicitly instead of making every caller unpack a tuple.
if hasattr(_native, "sar"):
    _sar_full = _native.sar

    @wraps(_sar_full)
    def sar_with_af(high, low, acceleration=0.02, maximum=0.2):
        """Finkit's parabolic SAR together with its acceleration-factor series."""
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        return _sar_full(high, low, acceleration=acceleration, maximum=maximum)

    sar_with_af = _translate_native_errors("sar_with_af", sar_with_af)

if hasattr(_native, "_fast_macd"):

    def macd(close, fastperiod=12, slowperiod=26, signalperiod=9):
        close = _as_contiguous_float64(close)
        # The native fast kernel already writes TA-Lib's public lookback
        # contract, including hidden pre-signal MACD state.
        return _native._fast_macd(close, fastperiod, slowperiod, signalperiod)

    macd = _translate_native_errors("macd", macd)

if hasattr(_native, "_fast_stoch"):

    def stoch(
        high,
        low,
        close,
        fastk_period=5,
        slowk_period=3,
        slowk_matype=0,
        slowd_period=3,
        slowd_matype=0,
    ):
        if slowk_matype != 0:
            raise InvalidParameterError("stoch currently supports slowk_matype=0 only")
        if slowd_matype != 0:
            raise InvalidParameterError("stoch currently supports slowd_matype=0 only")
        high = _as_contiguous_float64(high)
        low = _as_contiguous_float64(low)
        close = _as_contiguous_float64(close)
        return _native._fast_stoch(
            high, low, close, fastk_period, slowk_period, slowd_period
        )

    stoch = _translate_native_errors("stoch", stoch)

elif "stoch" in globals():
    _stoch_impl = stoch

    def stoch(
        high,
        low,
        close,
        fastk_period=5,
        slowk_period=3,
        slowk_matype=0,
        slowd_period=3,
        slowd_matype=0,
    ):
        if slowk_matype != 0:
            raise InvalidParameterError("stoch currently supports slowk_matype=0 only")
        if slowd_matype != 0:
            raise InvalidParameterError("stoch currently supports slowd_matype=0 only")
        return _stoch_impl(
            high,
            low,
            close,
            fastk_period=fastk_period,
            slowk_period=slowk_period,
            slowd_period=slowd_period,
        )


def _typed_reduce(values, f32_name, f64_name):
    array, scalar_type = _as_contiguous_reduction_input(values)
    native = getattr(_native, f32_name if array.dtype == np.float32 else f64_name)
    result = native(array)
    return scalar_type(result)


def reduce_sum(values):
    return _typed_reduce(values, "_reduce_sum_f32", "_reduce_sum_f64")


def reduce_mean(values):
    return _typed_reduce(values, "_reduce_mean_f32", "_reduce_mean_f64")


def reduce_min(values):
    return _typed_reduce(values, "_reduce_min_f32", "_reduce_min_f64")


def reduce_max(values):
    return _typed_reduce(values, "_reduce_max_f32", "_reduce_max_f64")


def reduce_stddev(values):
    return _typed_reduce(values, "_reduce_stddev_f32", "_reduce_stddev_f64")


def register_accessor():
    TaAccessor._register()


if hasattr(_native, "cumsum"):
    # The compatibility binding already returns a NumPy array. Expose its
    # native callable directly instead of wrapping it with the legacy
    # list-to-array result converter on every call.
    cumsum = _native.cumsum


# `KlineData`/`KlineChart` arrive with the native star-import above (the
# `#[pyclass(name = ...)]` on the Rust structs makes those the registered names),
# so they are listed here only to document the assured surface; `dict.fromkeys`
# keeps a name from appearing twice when the native module already exports it.
__all__ = list(dict.fromkeys(list(_native_all) + [
    "KlineData",
    "KlineChart",
    "FinkitError",
    "InsufficientDataError",
    "InvalidParameterError",
    "IndicatorNotFoundError",
    "TaAccessor",
    "OpenAPSource",
    "openap_source",
    "read_factor_dataset",
    "load_aqr_dataset",
    "load_aqr_factor_data",
    "load_dgtw_dataset",
    "load_fixed_income_factor_data",
    "load_french_factor_data",
    "load_goyal_welch_predictors",
    "load_hxz_factor_data",
    "load_jkp_dataset",
    "load_option_factor_data",
    "load_china_global_q_dataset",
    "load_pastor_stambaugh_dataset",
    "factor_catalog",
    "register_accessor",
    "reduce_sum",
    "reduce_mean",
    "reduce_min",
    "reduce_max",
    "reduce_stddev",
]))
if "stddev" in globals() and "stddev" not in __all__:
    __all__.append("stddev")
if "correl" in globals() and "correl" not in __all__:
    __all__.append("correl")
if "sar_with_af" in globals() and "sar_with_af" not in __all__:
    __all__.append("sar_with_af")
