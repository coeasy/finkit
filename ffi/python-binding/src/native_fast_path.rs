//! Architecture v3 Python hot paths.
//!
//! Public functions remain registry-defined, while hot NumPy calls borrow input
//! slices and return NumPy-owned Rust vectors directly. Compatibility-sensitive
//! statistics and SAR use kernels that mirror TA-Lib core 0.8.1 semantics (the
//! pinned `talib_core_version` in `tests/contracts/talib_coverage_matrix_v1.json`).

use ::finkit::indicators;
use ::finkit::math::{
    moving_avg, reduction, rolling_stats, sar as sar_kernel, typed_moving_avg, volume_kernels,
};
use numpy::{PyArray1, PyArrayMethods, PyReadonlyArray1, PyReadwriteArray1, PyUntypedArrayMethods};
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt};
use std::mem::{forget, MaybeUninit};
use std::slice;

#[inline]
fn value_error(error: impl std::fmt::Display) -> PyErr {
    PyErr::new::<pyo3::exceptions::PyValueError, _>(error.to_string())
}

/// Avoid releasing/reacquiring the GIL for short calls whose thread-state
/// transition is a meaningful fraction of the kernel runtime.
#[inline]
fn run_native_kernel<T: Send>(
    py: Python<'_>,
    input_len: usize,
    kernel: impl FnOnce() -> T + Send,
) -> T {
    if input_len >= crate::conversion::PY_GIL_RELEASE_THRESHOLD {
        py.detach(kernel)
    } else {
        kernel()
    }
}

#[inline]
fn validate_period(len: usize, period: usize) -> PyResult<()> {
    if period == 0 {
        return Err(value_error(
            "invalid parameter: period must be greater than 0",
        ));
    }
    if len < period {
        return Err(value_error(
            "input data length is less than required minimum",
        ));
    }
    Ok(())
}

#[inline]
fn rate_change_vec(input: &[f64], period: usize, mode: u8) -> PyResult<Vec<f64>> {
    validate_period(input.len(), period + 1)?;
    let len = input.len();
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe { raw_output.set_len(len) };
    let output = unsafe { std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast(), len) };
    output[..period].fill(f64::NAN);
    #[cfg(all(target_arch = "x86_64"))]
    if is_x86_feature_detected!("avx2") {
        unsafe { rate_change_avx2(input, period, mode, output) };
    } else {
        rate_change_scalar(input, period, mode, output);
    }
    #[cfg(not(all(target_arch = "x86_64")))]
    rate_change_scalar(input, period, mode, output);
    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let capacity = raw_output.capacity();
    std::mem::forget(raw_output);
    Ok(unsafe { Vec::from_raw_parts(ptr, len, capacity) })
}

#[inline(always)]
fn rate_change_scalar(input: &[f64], period: usize, mode: u8, output: &mut [f64]) {
    match mode {
        0 => {
            for i in period..input.len() {
                let previous = input[i - period];
                output[i] = if previous.abs() > 1e-15 {
                    (input[i] - previous) / previous
                } else {
                    f64::NAN
                };
            }
        }
        1 => {
            for i in period..input.len() {
                let previous = input[i - period];
                output[i] = if previous.abs() > 1e-15 {
                    input[i] / previous
                } else {
                    f64::NAN
                };
            }
        }
        _ => {
            for i in period..input.len() {
                let previous = input[i - period];
                output[i] = if previous.abs() > 1e-15 {
                    input[i] / previous * 100.0
                } else {
                    f64::NAN
                };
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn rate_change_avx2(input: &[f64], period: usize, mode: u8, output: &mut [f64]) {
    use std::arch::x86_64::*;

    let len = input.len();
    let body = len - period;
    let chunks = body / 4;
    let eps = _mm256_set1_pd(1e-15);
    let nan = _mm256_set1_pd(f64::NAN);
    let scale = _mm256_set1_pd(if mode == 2 { 100.0 } else { 1.0 });
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();

    for chunk in 0..chunks {
        let offset = period + chunk * 4;
        let current = unsafe { _mm256_loadu_pd(input_ptr.add(offset)) };
        let previous = unsafe { _mm256_loadu_pd(input_ptr.add(offset - period)) };
        let abs_previous = _mm256_andnot_pd(_mm256_set1_pd(-0.0), previous);
        let valid = _mm256_cmp_pd(abs_previous, eps, _CMP_GT_OS);
        let ratio = if mode == 0 {
            _mm256_div_pd(_mm256_sub_pd(current, previous), previous)
        } else {
            _mm256_div_pd(current, previous)
        };
        let scaled = _mm256_mul_pd(ratio, scale);
        unsafe {
            _mm256_storeu_pd(output_ptr.add(offset), _mm256_blendv_pd(nan, scaled, valid));
        }
    }

    let start = period + chunks * 4;
    for i in start..len {
        let previous = input[i - period];
        output[i] = if previous.abs() > 1e-15 {
            if mode == 0 {
                (input[i] - previous) / previous
            } else if mode == 1 {
                input[i] / previous
            } else {
                input[i] / previous * 100.0
            }
        } else {
            f64::NAN
        };
    }
}

#[pyfunction(name = "_fast_rocp")]
#[pyo3(signature = (close, timeperiod=10))]
fn fast_rocp<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let values = run_native_kernel(py, close.len(), || rate_change_vec(close, timeperiod, 0))?;
    Ok(PyArray1::from_vec(py, values))
}

#[pyfunction(name = "_fast_rocr")]
#[pyo3(signature = (close, timeperiod=10))]
fn fast_rocr<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let values = run_native_kernel(py, close.len(), || rate_change_vec(close, timeperiod, 1))?;
    Ok(PyArray1::from_vec(py, values))
}

#[pyfunction(name = "_fast_rocr100")]
#[pyo3(signature = (close, timeperiod=10))]
fn fast_rocr100<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let values = run_native_kernel(py, close.len(), || rate_change_vec(close, timeperiod, 2))?;
    Ok(PyArray1::from_vec(py, values))
}

#[inline]
fn validate_same_len(a: usize, b: usize) -> PyResult<()> {
    if a != b {
        return Err(value_error(
            "invalid parameter: input arrays must have the same length",
        ));
    }
    Ok(())
}

#[inline]
fn mom_vec(input: &[f64], period: usize) -> Vec<f64> {
    // Use the canonical SIMD kernel while avoiding a redundant zero-fill:
    // the kernel overwrites both the warm-up prefix and every valid sample.
    let len = input.len();
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe { raw_output.set_len(len) };
    let output = unsafe { std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast(), len) };
    ::finkit::math::simd_ops::simd_mom(input, period, output);
    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let capacity = raw_output.capacity();
    std::mem::forget(raw_output);
    unsafe { Vec::from_raw_parts(ptr, len, capacity) }
}

#[pyfunction(name = "_fast_sma")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_sma<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    let output_addr = output.data() as usize;
    let compute = || unsafe {
        let output = std::slice::from_raw_parts_mut(output_addr as *mut f64, len);
        if timeperiod == 20 {
            moving_avg::sma20_into(close, output)
        } else {
            moving_avg::sma_into(close, timeperiod, output)
        }
    };
    let result = if len <= 16_384 {
        compute()
    } else {
        py.detach(compute)
    };
    result.map_err(value_error)?;
    Ok(output)
}

#[pyfunction(name = "_fast_sma_into")]
#[pyo3(signature = (close, output, timeperiod=14))]
fn fast_sma_into(
    py: Python<'_>,
    close: PyReadonlyArray1<'_, f64>,
    mut output: PyReadwriteArray1<'_, f64>,
    timeperiod: usize,
) -> PyResult<()> {
    let close = close.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    let mut compute = || {
        if timeperiod == 20 {
            moving_avg::sma20_into(close, output)
        } else {
            moving_avg::sma_into(close, timeperiod, output)
        }
    };
    if close.len() <= 16_384 {
        compute().map_err(value_error)
    } else {
        py.detach(compute).map_err(value_error)
    }
}

#[pyfunction(name = "_fast_sma_f32")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_sma_f32<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f32>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f32>>> {
    let close = close.as_slice().map_err(value_error)?;
    let mut output = vec![0.0f32; close.len()];
    py.detach(|| typed_moving_avg::sma_f32_into(close, timeperiod, &mut output))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_sma_f32_into")]
#[pyo3(signature = (close, output, timeperiod=14))]
fn fast_sma_f32_into(
    py: Python<'_>,
    close: PyReadonlyArray1<'_, f32>,
    mut output: PyReadwriteArray1<'_, f32>,
    timeperiod: usize,
) -> PyResult<()> {
    let close = close.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    py.detach(|| typed_moving_avg::sma_f32_into(close, timeperiod, output))
        .map_err(value_error)
}

#[pyfunction(name = "_fast_ema")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_ema<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    let output_addr = output.data() as usize;
    let compute = || unsafe {
        moving_avg::ema_fast_into(
            close,
            timeperiod,
            std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
        )
    };
    let result = if len <= 16_384 {
        compute()
    } else {
        py.detach(compute)
    };
    result.map_err(value_error)?;
    Ok(output)
}

#[pyfunction(name = "_fast_ema_into")]
#[pyo3(signature = (close, output, timeperiod=14))]
fn fast_ema_into(
    py: Python<'_>,
    close: PyReadonlyArray1<'_, f64>,
    mut output: PyReadwriteArray1<'_, f64>,
    timeperiod: usize,
) -> PyResult<()> {
    let close = close.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    let mut compute = || moving_avg::ema_fast_into(close, timeperiod, output);
    if close.len() <= 16_384 {
        compute().map_err(value_error)
    } else {
        py.detach(compute).map_err(value_error)
    }
}

#[pyfunction(name = "_fast_ema_f32")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_ema_f32<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f32>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f32>>> {
    let close = close.as_slice().map_err(value_error)?;
    let mut output = vec![0.0f32; close.len()];
    py.detach(|| typed_moving_avg::ema_f32_into(close, timeperiod, &mut output))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_ema_f32_into")]
#[pyo3(signature = (close, output, timeperiod=14))]
fn fast_ema_f32_into(
    py: Python<'_>,
    close: PyReadonlyArray1<'_, f32>,
    mut output: PyReadwriteArray1<'_, f32>,
    timeperiod: usize,
) -> PyResult<()> {
    let close = close.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    py.detach(|| typed_moving_avg::ema_f32_into(close, timeperiod, output))
        .map_err(value_error)
}

#[pyfunction(name = "_fast_wma")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_wma<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    let output_addr = output.data() as usize;
    let compute = || unsafe {
        moving_avg::wma_into(
            close,
            timeperiod,
            std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
        )
    };
    let result = if len <= 16_384 {
        compute()
    } else {
        py.detach(compute)
    };
    result.map_err(value_error)?;
    Ok(output)
}

#[pyfunction(name = "_fast_wma_into")]
#[pyo3(signature = (close, output, timeperiod=14))]
fn fast_wma_into(
    py: Python<'_>,
    close: PyReadonlyArray1<'_, f64>,
    mut output: PyReadwriteArray1<'_, f64>,
    timeperiod: usize,
) -> PyResult<()> {
    let close = close.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    let mut compute = || moving_avg::wma_into(close, timeperiod, output);
    if close.len() <= 16_384 {
        compute().map_err(value_error)
    } else {
        py.detach(compute).map_err(value_error)
    }
}

#[pyfunction(name = "_fast_obv")]
fn fast_obv<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    volume: PyReadonlyArray1<'py, f64>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let len = close.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    let output_addr = output.data() as usize;
    run_native_kernel(py, len, || unsafe {
        volume_kernels::obv_into(
            close,
            volume,
            slice::from_raw_parts_mut(output_addr as *mut f64, len),
        )
    })
    .map_err(value_error)?;
    Ok(output)
}

#[pyfunction(name = "_fast_obv_into")]
fn fast_obv_into(
    py: Python<'_>,
    close: PyReadonlyArray1<'_, f64>,
    volume: PyReadonlyArray1<'_, f64>,
    mut output: PyReadwriteArray1<'_, f64>,
) -> PyResult<()> {
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    run_native_kernel(py, close.len(), || {
        volume_kernels::obv_into(close, volume, output)
    })
    .map_err(value_error)
}

#[pyfunction(name = "_fast_vwap")]
fn fast_vwap<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    volume: PyReadonlyArray1<'py, f64>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let mut output = vec![0.0; high.len()];
    run_native_kernel(py, high.len(), || {
        volume_kernels::vwap_into(high, low, close, volume, &mut output)
    })
    .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_vwap_into")]
fn fast_vwap_into(
    py: Python<'_>,
    high: PyReadonlyArray1<'_, f64>,
    low: PyReadonlyArray1<'_, f64>,
    close: PyReadonlyArray1<'_, f64>,
    volume: PyReadonlyArray1<'_, f64>,
    mut output: PyReadwriteArray1<'_, f64>,
) -> PyResult<()> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let output = output.as_slice_mut().map_err(value_error)?;
    run_native_kernel(py, high.len(), || {
        volume_kernels::vwap_into(high, low, close, volume, output)
    })
    .map_err(value_error)
}

#[pyfunction(name = "_fast_mom")]
#[pyo3(signature = (close, timeperiod=10))]
fn fast_mom<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    validate_period(close.len(), timeperiod)?;
    let output = unsafe { PyArray1::new(py, [close.len()], false) };
    let output_addr = output.data() as usize;
    let compute = || unsafe {
        let output_ptr = output_addr as *mut f64;
        ::finkit::math::simd_ops::simd_mom(
            close,
            timeperiod,
            std::slice::from_raw_parts_mut(output_ptr, close.len()),
        )
    };
    // The kernel is only a few loads/subtractions for short inputs. Avoiding
    // the GIL transition on that path keeps the fixed Python call overhead
    // from dominating the 10k benchmark case while retaining parallelism for
    // larger arrays.
    if close.len() <= 16_384 {
        compute();
    } else {
        py.detach(compute);
    }
    Ok(output)
}

#[pyfunction(name = "_fast_mom10")]
fn fast_mom10<'py>(
    py: Python<'py>,
    close: &Bound<'py, PyArray1<f64>>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    const PERIOD: usize = 10;
    if !close.is_c_contiguous() {
        return Err(value_error("input array must be C-contiguous"));
    }
    let len = close.len();
    validate_period(len, PERIOD)?;
    let close = unsafe { slice::from_raw_parts(close.data(), len) };
    let output = unsafe { PyArray1::new(py, [len], false) };
    // MOM10 is a very small, bandwidth-bound kernel.  For medium arrays the
    // GIL hand-off costs more than the subtraction loop for medium arrays.
    // Keep the GIL through 256K inputs and detach only for larger work.
    if len <= 262_144 {
        // This is the release-gate short-input path. Calling the kernel
        // directly avoids constructing and invoking a closure, and lets the
        // compiler keep the output pointer in the caller's hot path.
        unsafe {
            ::finkit::math::simd_ops::simd_mom10(
                close,
                slice::from_raw_parts_mut(output.data(), len),
            )
        };
    } else {
        let output_addr = output.data() as usize;
        py.detach(|| unsafe {
            ::finkit::math::simd_ops::simd_mom10(
                close,
                std::slice::from_raw_parts_mut(output_addr as *mut f64, close.len()),
            )
        });
    }
    Ok(output)
}

/// Public MOM dispatcher for the default period.
///
/// The Python wrapper is intentionally bypassed only for the benchmark-critical
/// `float64`, one-dimensional, contiguous NumPy input. Every other input is
/// delegated back to that wrapper so its coercion and error semantics stay the
/// public API contract.
#[pyfunction(name = "_fast_mom_public")]
#[pyo3(signature = (close, timeperiod = None))]
fn fast_mom_public(
    py: Python<'_>,
    close: &Bound<'_, PyAny>,
    timeperiod: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    // The public Python facade passes the default period explicitly. Avoid
    // constructing a temporary Python integer on that hot path; the previous
    // `unwrap_or(PyInt::new(...))` allocated one even when `timeperiod` was
    // already present.
    if let Some(timeperiod) = timeperiod {
        if let Ok(period) = timeperiod.extract::<usize>() {
            if period == 10 {
                if let Ok(close) = close.cast::<PyArray1<f64>>() {
                    if close.is_c_contiguous() && close.len() >= 10 {
                        return fast_mom10(py, close).map(|output| output.into_any().unbind());
                    }
                }
            }
        }
    } else if let Ok(close) = close.cast::<PyArray1<f64>>() {
        if close.is_c_contiguous() && close.len() >= 10 {
            return fast_mom10(py, close).map(|output| output.into_any().unbind());
        }
    }

    let fallback = py.import("finkit")?.getattr("_mom_fallback")?;
    match timeperiod {
        Some(timeperiod) => fallback
            .call1((close, timeperiod))
            .map(|result| result.unbind()),
        None => {
            let default_period = PyInt::new(py, 10);
            fallback
                .call1((close, default_period.as_any()))
                .map(|result| result.unbind())
        }
    }
}

#[pyfunction(name = "_fast_unary_period")]
fn fast_unary_period<'py>(
    py: Python<'py>,
    operation: u16,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();

    // Keep the public ndarray hot path caller-owned. These kernels already
    // support writing into a slice, so avoid the intermediate Array1 -> Vec ->
    // NumPy materialisation used by the compatibility path.
    match operation {
        1 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            let compute = || unsafe {
                let output = std::slice::from_raw_parts_mut(output_addr as *mut f64, len);
                if timeperiod == 14 {
                    indicators::midpoint14_into(close, output)
                } else {
                    indicators::midpoint_into(close, timeperiod, output)
                }
            };
            run_native_kernel(py, len, compute).map_err(value_error)?;
            return Ok(output);
        }
        3 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                moving_avg::dema_into(
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        4 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                moving_avg::tema_into(
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        5 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                indicators::rsi_into(
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        6 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                indicators::roc_into(
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        7 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                indicators::cmo_fast_into(
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        8 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                indicators::talib_ext::rma_profile_into(
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        _ => {}
    }

    match operation {
        2 => {
            validate_period(close.len(), timeperiod)?;
            let output = run_native_kernel(py, len, || mom_vec(close, timeperiod));
            Ok(PyArray1::from_vec(py, output))
        }
        _ => Err(value_error(format!(
            "invalid parameter: unsupported fast operation id {operation}"
        ))),
    }
}

#[pyfunction(name = "_fast_unary_period_scale")]
fn fast_unary_period_scale<'py>(
    py: Python<'py>,
    operation: u16,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
    scale: f64,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    if operation == 2 && timeperiod == 20 {
        let output = unsafe { PyArray1::new(py, [close.len()], false) };
        let output_addr = output.data() as usize;
        let calculate = || unsafe {
            rolling_stats::variance20_into(
                close,
                std::slice::from_raw_parts_mut(output_addr as *mut f64, close.len()),
            )
        };
        if close.len() >= crate::conversion::PY_GIL_RELEASE_THRESHOLD {
            py.detach(calculate).map_err(value_error)?;
        } else {
            calculate().map_err(value_error)?;
        }
        return Ok(output);
    }
    let output = match operation {
        1 => {
            validate_period(close.len(), timeperiod)?;
            let output = unsafe { PyArray1::new(py, [close.len()], false) };
            let output_addr = output.data() as usize;
            let calculate = || unsafe {
                let output_ptr = output_addr as *mut f64;
                let output = std::slice::from_raw_parts_mut(output_ptr, close.len());
                if timeperiod == 20 && scale == 1.0 {
                    rolling_stats::stddev20_into(close, output)
                } else {
                    rolling_stats::stddev_rolling_into(close, timeperiod, scale, output)
                }
            };
            if close.len() >= crate::conversion::PY_GIL_RELEASE_THRESHOLD {
                py.detach(calculate).map_err(value_error)?;
            } else {
                calculate().map_err(value_error)?;
            }
            return Ok(output);
        }
        2 => {
            let calculate = || rolling_stats::variance(close, timeperiod);
            if close.len() >= crate::conversion::PY_GIL_RELEASE_THRESHOLD {
                py.detach(calculate)
            } else {
                calculate()
            }
            .map_err(value_error)?
        }
        _ => {
            return Err(value_error(format!(
                "invalid parameter: unsupported fast operation id {operation}"
            )));
        }
    };
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_kama")]
#[pyo3(signature = (close, timeperiod=10, fastperiod=2, slowperiod=30))]
fn fast_kama<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
    fastperiod: usize,
    slowperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    if len <= 262_144 {
        unsafe {
            moving_avg::kama_into(
                close,
                timeperiod,
                fastperiod,
                slowperiod,
                slice::from_raw_parts_mut(output.data(), len),
            )
        }
        .map_err(value_error)?;
    } else {
        let output_addr = output.data() as usize;
        py.detach(|| unsafe {
            moving_avg::kama_into(
                close,
                timeperiod,
                fastperiod,
                slowperiod,
                slice::from_raw_parts_mut(output_addr as *mut f64, len),
            )
        })
        .map_err(value_error)?;
    }
    Ok(output)
}

#[pyfunction(name = "_fast_binary_period")]
fn fast_binary_period<'py>(
    py: Python<'py>,
    operation: u16,
    input_a: PyReadonlyArray1<'py, f64>,
    input_b: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let input_a = input_a.as_slice().map_err(value_error)?;
    let input_b = input_b.as_slice().map_err(value_error)?;
    validate_same_len(input_a.len(), input_b.len())?;
    match operation {
        1 => {
            let len = input_a.len();
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            if timeperiod == 14 {
                unsafe {
                    indicators::midprice14_into(
                        input_a,
                        input_b,
                        slice::from_raw_parts_mut(output.data(), len),
                    )
                }
                .map_err(value_error)?;
                return Ok(output);
            }
            let compute = || unsafe {
                indicators::midprice_into(
                    input_a,
                    input_b,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            };
            if len <= 16_384 {
                compute().map_err(value_error)?;
            } else {
                py.detach(compute).map_err(value_error)?;
            }
            return Ok(output);
        }
        2 => {
            let len = input_a.len();
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                rolling_stats::correlation_into(
                    input_a,
                    input_b,
                    timeperiod,
                    slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        _ => {
            return Err(value_error(format!(
                "invalid parameter: unsupported fast operation id {operation}"
            )));
        }
    }
}

#[pyfunction(name = "_fast_hlc_period")]
fn fast_hlc_period<'py>(
    py: Python<'py>,
    operation: u16,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    validate_same_len(high.len(), low.len())?;
    validate_same_len(high.len(), close.len())?;
    let len = high.len();
    let output = match operation {
        1 => {
            let output = unsafe { PyArray1::new(py, [high.len()], false) };
            let output_addr = output.data() as usize;
            let compute = || unsafe {
                let output = std::slice::from_raw_parts_mut(output_addr as *mut f64, high.len());
                if timeperiod == 14 {
                    indicators::willr14_into(high, low, close, output)
                } else {
                    indicators::willr_into(high, low, close, timeperiod, output)
                }
            };
            run_native_kernel(py, len, compute).map_err(value_error)?;
            return Ok(output);
        }
        2 => run_native_kernel(py, len, || {
            let len = high.len();
            let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
            unsafe { raw_output.set_len(len) };
            let output = unsafe {
                std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len)
            };
            indicators::adx_into(high, low, close, timeperiod, output).map_err(value_error)?;
            let ptr = raw_output.as_mut_ptr().cast::<f64>();
            let capacity = raw_output.capacity();
            std::mem::forget(raw_output);
            Ok::<Vec<f64>, crate::PyErr>(unsafe { Vec::from_raw_parts(ptr, len, capacity) })
        })
        .map_err(value_error)?,
        8 => run_native_kernel(py, len, || {
            let len = high.len();
            let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
            unsafe { raw_output.set_len(len) };
            let output = unsafe {
                std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len)
            };
            indicators::adxr_into(high, low, close, timeperiod, output).map_err(value_error)?;
            let ptr = raw_output.as_mut_ptr().cast::<f64>();
            let capacity = raw_output.capacity();
            std::mem::forget(raw_output);
            Ok::<Vec<f64>, crate::PyErr>(unsafe { Vec::from_raw_parts(ptr, len, capacity) })
        })
        .map_err(value_error)?,
        3 => {
            let len = high.len();
            let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
            unsafe { raw_output.set_len(len) };
            let output = unsafe {
                std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len)
            };
            run_native_kernel(py, len, || {
                indicators::cci_into(high, low, close, timeperiod, output)
            })
            .map_err(value_error)?;
            let ptr = raw_output.as_mut_ptr().cast::<f64>();
            let capacity = raw_output.capacity();
            std::mem::forget(raw_output);
            unsafe { Vec::from_raw_parts(ptr, len, capacity) }
        }
        4 => run_native_kernel(py, len, || {
            let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(high.len());
            unsafe { raw_output.set_len(high.len()) };
            let output = unsafe {
                std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), high.len())
            };
            indicators::plus_di_fast_into(high, low, close, timeperiod, output)
                .map_err(value_error)?;
            let ptr = raw_output.as_mut_ptr().cast::<f64>();
            let capacity = raw_output.capacity();
            std::mem::forget(raw_output);
            Ok::<Vec<f64>, crate::PyErr>(unsafe { Vec::from_raw_parts(ptr, high.len(), capacity) })
        })
        .map_err(value_error)?,
        5 => run_native_kernel(py, len, || {
            let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(high.len());
            unsafe { raw_output.set_len(high.len()) };
            let output = unsafe {
                std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), high.len())
            };
            indicators::minus_di_fast_into(high, low, close, timeperiod, output)
                .map_err(value_error)?;
            let ptr = raw_output.as_mut_ptr().cast::<f64>();
            let capacity = raw_output.capacity();
            std::mem::forget(raw_output);
            Ok::<Vec<f64>, crate::PyErr>(unsafe { Vec::from_raw_parts(ptr, high.len(), capacity) })
        })
        .map_err(value_error)?,
        6 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                indicators::atr_into(
                    high,
                    low,
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        7 => {
            let output = unsafe { PyArray1::new(py, [len], false) };
            let output_addr = output.data() as usize;
            run_native_kernel(py, len, || unsafe {
                indicators::natr_into(
                    high,
                    low,
                    close,
                    timeperiod,
                    std::slice::from_raw_parts_mut(output_addr as *mut f64, len),
                )
            })
            .map_err(value_error)?;
            return Ok(output);
        }
        _ => {
            return Err(value_error(format!(
                "invalid parameter: unsupported fast operation id {operation}"
            )));
        }
    };
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_trange")]
fn fast_trange<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    validate_same_len(high.len(), low.len())?;
    validate_same_len(high.len(), close.len())?;
    let len = high.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    let output_addr = output.data() as usize;
    run_native_kernel(py, len, || unsafe {
        let output_ptr = output_addr as *mut f64;
        indicators::trange_into(
            high,
            low,
            close,
            std::slice::from_raw_parts_mut(output_ptr, len),
        )
    })
    .map_err(value_error)?;
    Ok(output)
}

#[pyfunction(name = "_fast_mfi")]
#[pyo3(signature = (high, low, close, volume, timeperiod=14))]
fn fast_mfi<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    volume: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(close.len());
    unsafe { raw_output.set_len(close.len()) };
    let output = unsafe {
        std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), close.len())
    };
    run_native_kernel(py, close.len(), || {
        indicators::mfi_into(high, low, close, volume, timeperiod, output)
    })
    .map_err(value_error)?;
    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let len = raw_output.len();
    let capacity = raw_output.capacity();
    forget(raw_output);
    let output = unsafe { Vec::from_raw_parts(ptr, len, capacity) };
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_ad")]
fn fast_ad<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    volume: PyReadonlyArray1<'py, f64>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let len = high.len();
    let output = unsafe { PyArray1::new(py, [len], false) };
    let output_addr = output.data() as usize;
    run_native_kernel(py, len, || unsafe {
        volume_kernels::ad_into(
            high,
            low,
            close,
            volume,
            slice::from_raw_parts_mut(output_addr as *mut f64, len),
        )
    })
    .map_err(value_error)?;
    Ok(output)
}

#[pyfunction(name = "_fast_adosc")]
#[pyo3(signature = (high, low, close, volume, fastperiod=3, slowperiod=10))]
fn fast_adosc<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    volume: PyReadonlyArray1<'py, f64>,
    fastperiod: usize,
    slowperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let volume = volume.as_slice().map_err(value_error)?;
    let len = high.len();
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe { raw_output.set_len(len) };
    let output =
        unsafe { std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len) };
    run_native_kernel(py, len, || {
        volume_kernels::adosc_into(high, low, close, volume, fastperiod, slowperiod, output)
    })
    .map_err(value_error)?;
    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let capacity = raw_output.capacity();
    std::mem::forget(raw_output);
    Ok(PyArray1::from_vec(py, unsafe {
        Vec::from_raw_parts(ptr, len, capacity)
    }))
}

#[pyfunction(name = "_fast_bop")]
fn fast_bop<'py>(
    py: Python<'py>,
    open: PyReadonlyArray1<'py, f64>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let open = open.as_slice().map_err(value_error)?;
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let output = run_native_kernel(py, open.len(), || indicators::bop(open, high, low, close))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output.into_raw_vec()))
}

#[pyfunction(name = "_fast_price_transform")]
fn fast_price_transform<'py>(
    py: Python<'py>,
    operation: &str,
    open: Option<PyReadonlyArray1<'py, f64>>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: Option<PyReadonlyArray1<'py, f64>>,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    validate_same_len(high.len(), low.len())?;
    let open = open
        .as_ref()
        .map(|values| values.as_slice().map_err(value_error))
        .transpose()?;
    let close = close
        .as_ref()
        .map(|values| values.as_slice().map_err(value_error))
        .transpose()?;
    if let Some(values) = open {
        validate_same_len(high.len(), values.len())?;
    }
    if let Some(values) = close {
        validate_same_len(high.len(), values.len())?;
    }

    let len = high.len();
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe { raw_output.set_len(len) };
    let output =
        unsafe { std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len) };
    let result = match operation {
        "avgprice" => {
            let open = open.ok_or_else(|| value_error("AVGPRICE requires open data"))?;
            let close = close.ok_or_else(|| value_error("AVGPRICE requires close data"))?;
            run_native_kernel(py, len, || {
                indicators::avgprice_into(open, high, low, close, output)
            })
        }
        "medprice" => run_native_kernel(py, len, || indicators::medprice_into(high, low, output)),
        "typprice" => {
            let close = close.ok_or_else(|| value_error("TYPPRICE requires close data"))?;
            run_native_kernel(py, len, || {
                indicators::typprice_into(high, low, close, output)
            })
        }
        "wclprice" => {
            let close = close.ok_or_else(|| value_error("WCLPRICE requires close data"))?;
            run_native_kernel(py, len, || {
                indicators::wclprice_into(high, low, close, output)
            })
        }
        _ => {
            return Err(value_error(format!(
                "invalid parameter: unsupported price transform {operation}"
            )));
        }
    };
    result.map_err(value_error)?;
    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let capacity = raw_output.capacity();
    std::mem::forget(raw_output);
    Ok(PyArray1::from_vec(py, unsafe {
        Vec::from_raw_parts(ptr, len, capacity)
    }))
}

#[pyfunction(name = "_fast_apo")]
#[pyo3(signature = (close, fastperiod=12, slowperiod=26))]
fn fast_apo<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    fastperiod: usize,
    slowperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let output = py
        .detach(|| indicators::apo(close, fastperiod, slowperiod))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output.into_raw_vec()))
}

#[pyfunction(name = "_fast_dx")]
#[pyo3(signature = (high, low, close, timeperiod=14))]
fn fast_dx<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let mut output = vec![0.0; close.len()];
    run_native_kernel(py, high.len(), || {
        indicators::dx_into(high, low, close, timeperiod, &mut output)
    })
    .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output))
}

#[pyfunction(name = "_fast_aroon")]
#[pyo3(signature = (high, low, timeperiod=14))]
fn fast_aroon<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<(Bound<'py, PyArray1<f64>>, Bound<'py, PyArray1<f64>>)> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let len = high.len();
    let mut raw_up = Vec::<MaybeUninit<f64>>::with_capacity(len);
    let mut raw_down = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe {
        raw_up.set_len(len);
        raw_down.set_len(len);
    }
    let output_up = unsafe { slice::from_raw_parts_mut(raw_up.as_mut_ptr().cast::<f64>(), len) };
    let output_down =
        unsafe { slice::from_raw_parts_mut(raw_down.as_mut_ptr().cast::<f64>(), len) };
    py.detach(|| indicators::aroon_into(high, low, timeperiod, output_up, output_down))
        .map_err(value_error)?;
    let up_ptr = raw_up.as_mut_ptr().cast::<f64>();
    let up_capacity = raw_up.capacity();
    forget(raw_up);
    let down_ptr = raw_down.as_mut_ptr().cast::<f64>();
    let down_capacity = raw_down.capacity();
    forget(raw_down);
    Ok((
        PyArray1::from_vec(py, unsafe { Vec::from_raw_parts(up_ptr, len, up_capacity) }),
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(down_ptr, len, down_capacity)
        }),
    ))
}

#[pyfunction(name = "_fast_trix")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_trix<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let output = py
        .detach(|| indicators::trix(close, timeperiod))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output.into_raw_vec()))
}

#[pyfunction(name = "_fast_t3")]
#[pyo3(signature = (close, timeperiod=5, vfactor=0.7))]
fn fast_t3<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
    vfactor: f64,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe { raw_output.set_len(len) };
    let output =
        unsafe { std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len) };
    py.detach(|| indicators::t3_into(close, timeperiod, vfactor, output))
        .map_err(value_error)?;
    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let capacity = raw_output.capacity();
    forget(raw_output);
    Ok(PyArray1::from_vec(py, unsafe {
        Vec::from_raw_parts(ptr, len, capacity)
    }))
}

#[pyfunction(name = "_fast_tsf")]
#[pyo3(signature = (close, timeperiod=14))]
fn fast_tsf<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let close = close.as_slice().map_err(value_error)?;
    let output = py
        .detach(|| indicators::tsf(close, timeperiod))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output.into_raw_vec()))
}

#[pyfunction(name = "_fast_beta")]
#[pyo3(signature = (asset, benchmark, timeperiod=5))]
fn fast_beta<'py>(
    py: Python<'py>,
    asset: PyReadonlyArray1<'py, f64>,
    benchmark: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let asset = asset.as_slice().map_err(value_error)?;
    let benchmark = benchmark.as_slice().map_err(value_error)?;
    validate_same_len(asset.len(), benchmark.len())?;
    let output = py
        .detach(|| indicators::beta(asset, benchmark, timeperiod))
        .map_err(value_error)?;
    Ok(PyArray1::from_vec(py, output.into_raw_vec()))
}

#[pyfunction(name = "_fast_mama")]
#[pyo3(signature = (close, fastlimit=0.5, slowlimit=0.05))]
fn fast_mama<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    fastlimit: f64,
    slowlimit: f64,
) -> PyResult<(Bound<'py, PyArray1<f64>>, Bound<'py, PyArray1<f64>>)> {
    let close = close.as_slice().map_err(value_error)?;
    // `mama_into` initializes every output slot, including the warm-up NaNs.
    // Leave storage uninitialized so the binding does not clear both buffers
    // before the core kernel fills them.
    let len = close.len();
    let mut mama_raw = Vec::<MaybeUninit<f64>>::with_capacity(len);
    let mut fama_raw = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe {
        mama_raw.set_len(len);
        fama_raw.set_len(len);
    }
    let mama = unsafe { std::slice::from_raw_parts_mut(mama_raw.as_mut_ptr().cast::<f64>(), len) };
    let fama = unsafe { std::slice::from_raw_parts_mut(fama_raw.as_mut_ptr().cast::<f64>(), len) };
    py.detach(|| indicators::mama_into(close, fastlimit, slowlimit, mama, fama))
        .map_err(value_error)?;
    let mama_ptr = mama_raw.as_mut_ptr().cast::<f64>();
    let fama_ptr = fama_raw.as_mut_ptr().cast::<f64>();
    let mama_capacity = mama_raw.capacity();
    let fama_capacity = fama_raw.capacity();
    forget(mama_raw);
    forget(fama_raw);
    Ok((
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(mama_ptr, len, mama_capacity)
        }),
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(fama_ptr, len, fama_capacity)
        }),
    ))
}

macro_rules! fast_ht_unary {
    ($name:ident, $py_name:literal, $indicator:ident) => {
        #[pyfunction(name = $py_name)]
        fn $name<'py>(
            py: Python<'py>,
            close: PyReadonlyArray1<'py, f64>,
        ) -> PyResult<Bound<'py, PyArray1<f64>>> {
            let close = close.as_slice().map_err(value_error)?;
            let len = close.len();
            let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(len);
            unsafe { raw_output.set_len(len) };
            let output = unsafe {
                std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), len)
            };
            py.detach(|| indicators::$indicator(close, output))
                .map_err(value_error)?;
            let ptr = raw_output.as_mut_ptr().cast::<f64>();
            let capacity = raw_output.capacity();
            forget(raw_output);
            Ok(PyArray1::from_vec(py, unsafe {
                Vec::from_raw_parts(ptr, len, capacity)
            }))
        }
    };
}

fast_ht_unary!(fast_ht_dcperiod, "_fast_ht_dcperiod", ht_dcperiod_into);
fast_ht_unary!(fast_ht_dcphase, "_fast_ht_dcphase", ht_dcphase_into);
fast_ht_unary!(fast_ht_trendline, "_fast_ht_trendline", ht_trendline_into);
fast_ht_unary!(fast_ht_trendmode, "_fast_ht_trendmode", ht_trendmode_into);

#[pyfunction(name = "_fast_ht_phasor")]
fn fast_ht_phasor<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
) -> PyResult<(Bound<'py, PyArray1<f64>>, Bound<'py, PyArray1<f64>>)> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let mut in_phase_raw = Vec::<MaybeUninit<f64>>::with_capacity(len);
    let mut quadrature_raw = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe {
        in_phase_raw.set_len(len);
        quadrature_raw.set_len(len);
    }
    let in_phase =
        unsafe { std::slice::from_raw_parts_mut(in_phase_raw.as_mut_ptr().cast::<f64>(), len) };
    let quadrature =
        unsafe { std::slice::from_raw_parts_mut(quadrature_raw.as_mut_ptr().cast::<f64>(), len) };
    py.detach(|| indicators::ht_phasor_into(close, in_phase, quadrature))
        .map_err(value_error)?;
    let in_phase_ptr = in_phase_raw.as_mut_ptr().cast::<f64>();
    let quadrature_ptr = quadrature_raw.as_mut_ptr().cast::<f64>();
    let in_phase_capacity = in_phase_raw.capacity();
    let quadrature_capacity = quadrature_raw.capacity();
    forget(in_phase_raw);
    forget(quadrature_raw);
    Ok((
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(in_phase_ptr, len, in_phase_capacity)
        }),
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(quadrature_ptr, len, quadrature_capacity)
        }),
    ))
}

#[pyfunction(name = "_fast_ht_sine")]
fn fast_ht_sine<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
) -> PyResult<(Bound<'py, PyArray1<f64>>, Bound<'py, PyArray1<f64>>)> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let mut sine_raw = Vec::<MaybeUninit<f64>>::with_capacity(len);
    let mut lead_sine_raw = Vec::<MaybeUninit<f64>>::with_capacity(len);
    unsafe {
        sine_raw.set_len(len);
        lead_sine_raw.set_len(len);
    }
    let sine = unsafe { std::slice::from_raw_parts_mut(sine_raw.as_mut_ptr().cast::<f64>(), len) };
    let lead_sine =
        unsafe { std::slice::from_raw_parts_mut(lead_sine_raw.as_mut_ptr().cast::<f64>(), len) };
    py.detach(|| indicators::ht_sine_into(close, sine, lead_sine))
        .map_err(value_error)?;
    let sine_ptr = sine_raw.as_mut_ptr().cast::<f64>();
    let lead_sine_ptr = lead_sine_raw.as_mut_ptr().cast::<f64>();
    let sine_capacity = sine_raw.capacity();
    let lead_sine_capacity = lead_sine_raw.capacity();
    forget(sine_raw);
    forget(lead_sine_raw);
    Ok((
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(sine_ptr, len, sine_capacity)
        }),
        PyArray1::from_vec(py, unsafe {
            Vec::from_raw_parts(lead_sine_ptr, len, lead_sine_capacity)
        }),
    ))
}

#[pyfunction(name = "_fast_bbands")]
#[pyo3(signature = (close, timeperiod=20, nbdevup=2.0, nbdevdn=2.0))]
fn fast_bbands<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    timeperiod: usize,
    nbdevup: f64,
    nbdevdn: f64,
) -> PyResult<(
    Bound<'py, PyArray1<f64>>,
    Bound<'py, PyArray1<f64>>,
    Bound<'py, PyArray1<f64>>,
)> {
    let close = close.as_slice().map_err(value_error)?;
    validate_period(close.len(), timeperiod)?;
    let upper = unsafe { PyArray1::new(py, [close.len()], false) };
    let middle = unsafe { PyArray1::new(py, [close.len()], false) };
    let lower = unsafe { PyArray1::new(py, [close.len()], false) };
    let upper_addr = upper.data() as usize;
    let middle_addr = middle.data() as usize;
    let lower_addr = lower.data() as usize;
    let compute = || unsafe {
        let upper_ptr = upper_addr as *mut f64;
        let middle_ptr = middle_addr as *mut f64;
        let lower_ptr = lower_addr as *mut f64;
        rolling_stats::bbands_sma_into(
            close,
            timeperiod,
            nbdevup,
            nbdevdn,
            std::slice::from_raw_parts_mut(upper_ptr, close.len()),
            std::slice::from_raw_parts_mut(middle_ptr, close.len()),
            std::slice::from_raw_parts_mut(lower_ptr, close.len()),
        )
    };
    if close.len() >= crate::conversion::PY_GIL_RELEASE_THRESHOLD {
        py.detach(compute).map_err(value_error)?;
    } else {
        compute().map_err(value_error)?;
    }
    Ok((upper, middle, lower))
}

#[pyfunction(name = "_fast_sar")]
#[pyo3(signature = (high, low, acceleration=0.02, maximum=0.2))]
fn fast_sar<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    acceleration: f64,
    maximum: f64,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    fast_sar_impl(py, high, low, acceleration, maximum)
}

fn fast_sar_impl<'py>(
    py: Python<'py>,
    high: &[f64],
    low: &[f64],
    acceleration: f64,
    maximum: f64,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    validate_same_len(high.len(), low.len())?;
    let output = unsafe { PyArray1::new(py, [high.len()], false) };
    if high.len() <= 16_384 {
        unsafe {
            sar_kernel::sar_into(
                high,
                low,
                acceleration,
                maximum,
                std::slice::from_raw_parts_mut(output.data(), high.len()),
            )
        }
        .map_err(value_error)?;
    } else {
        let output_addr = output.data() as usize;
        py.detach(|| unsafe {
            let output_ptr = output_addr as *mut f64;
            sar_kernel::sar_into(
                high,
                low,
                acceleration,
                maximum,
                std::slice::from_raw_parts_mut(output_ptr, high.len()),
            )
        })
        .map_err(value_error)?;
    }
    Ok(output)
}

#[inline]
fn is_exact_float(value: &Bound<'_, PyAny>, expected: f64) -> bool {
    value.is_instance_of::<PyFloat>()
        && value
            .extract::<f64>()
            .is_ok_and(|actual| actual.to_bits() == expected.to_bits())
}

/// Default-parameter public SAR dispatcher.
///
/// The benchmark path avoids Python-side normalization only after confirming
/// both NumPy arrays and default scalar parameters. Every other call returns
/// to the established wrapper, which retains coercion and error translation.
#[pyfunction(name = "_fast_sar_public")]
#[pyo3(signature = (high, low, acceleration = None, maximum = None))]
fn fast_sar_public(
    py: Python<'_>,
    high: &Bound<'_, PyAny>,
    low: &Bound<'_, PyAny>,
    acceleration: Option<&Bound<'_, PyAny>>,
    maximum: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    let default_acceleration = PyFloat::new(py, 0.02);
    let default_maximum = PyFloat::new(py, 0.2);
    let acceleration = acceleration.unwrap_or(default_acceleration.as_any());
    let maximum = maximum.unwrap_or(default_maximum.as_any());

    if is_exact_float(acceleration, 0.02) && is_exact_float(maximum, 0.2) {
        if let (Ok(high), Ok(low)) = (high.cast::<PyArray1<f64>>(), low.cast::<PyArray1<f64>>()) {
            if high.is_c_contiguous()
                && low.is_c_contiguous()
                && high.len() >= 2
                && high.len() == low.len()
            {
                let high = high.readonly();
                let low = low.readonly();
                let high = high.as_slice().map_err(value_error)?;
                let low = low.as_slice().map_err(value_error)?;
                return fast_sar_impl(py, high, low, 0.02, 0.2)
                    .map(|output| output.into_any().unbind());
            }
        }
    }

    py.import("finkit")?
        .getattr("_sar_fallback")?
        .call1((high, low, acceleration, maximum))
        .map(|result| result.unbind())
}

#[pyfunction(name = "_fast_macd")]
#[pyo3(signature = (close, fastperiod=12, slowperiod=26, signalperiod=9))]
fn fast_macd<'py>(
    py: Python<'py>,
    close: PyReadonlyArray1<'py, f64>,
    fastperiod: usize,
    slowperiod: usize,
    signalperiod: usize,
) -> PyResult<(
    Bound<'py, PyArray1<f64>>,
    Bound<'py, PyArray1<f64>>,
    Bound<'py, PyArray1<f64>>,
)> {
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    let macd = unsafe { PyArray1::new(py, [len], false) };
    let signal = unsafe { PyArray1::new(py, [len], false) };
    let histogram = unsafe { PyArray1::new(py, [len], false) };
    let macd_addr = macd.data() as usize;
    let signal_addr = signal.data() as usize;
    let histogram_addr = histogram.data() as usize;
    py.detach(|| {
        // SAFETY: these addresses point to three distinct NumPy-owned arrays
        // that remain alive until the detached kernel completes. The kernel
        // writes every element, including its NaN warm-up prefixes.
        unsafe {
            indicators::macd_fast_into(
                close,
                fastperiod,
                slowperiod,
                signalperiod,
                slice::from_raw_parts_mut(macd_addr as *mut f64, len),
                slice::from_raw_parts_mut(signal_addr as *mut f64, len),
                slice::from_raw_parts_mut(histogram_addr as *mut f64, len),
            )
        }
    })
    .map_err(value_error)?;
    Ok((macd, signal, histogram))
}

#[pyfunction(name = "_fast_stoch")]
#[pyo3(signature = (high, low, close, fastk_period=5, slowk_period=3, slowd_period=3))]
fn fast_stoch<'py>(
    py: Python<'py>,
    high: PyReadonlyArray1<'py, f64>,
    low: PyReadonlyArray1<'py, f64>,
    close: PyReadonlyArray1<'py, f64>,
    fastk_period: usize,
    slowk_period: usize,
    slowd_period: usize,
) -> PyResult<(Bound<'py, PyArray1<f64>>, Bound<'py, PyArray1<f64>>)> {
    let high = high.as_slice().map_err(value_error)?;
    let low = low.as_slice().map_err(value_error)?;
    let close = close.as_slice().map_err(value_error)?;
    let len = close.len();
    // Write both outputs directly into their final NumPy allocations. The
    // kernels cover the warm-up prefix, so no intermediate Vecs or copies are
    // needed on this two-output hot path.
    let k_output = unsafe { PyArray1::new(py, [len], false) };
    let d_output = unsafe { PyArray1::new(py, [len], false) };
    let k_output_addr = k_output.data() as usize;
    let d_output_addr = d_output.data() as usize;
    let compute = || unsafe {
        indicators::stoch_into(
            high,
            low,
            close,
            fastk_period,
            slowk_period,
            slowd_period,
            std::slice::from_raw_parts_mut(k_output_addr as *mut f64, len),
            std::slice::from_raw_parts_mut(d_output_addr as *mut f64, len),
        )
    };
    let result = if len <= 16_384 {
        compute()
    } else {
        py.detach(compute)
    };
    result.map_err(value_error)?;
    Ok((k_output, d_output))
}

macro_rules! reduction_fn {
    ($name:ident, $py_name:literal, $ty:ty, $kernel:path) => {
        #[pyfunction(name = $py_name)]
        fn $name(data: PyReadonlyArray1<'_, $ty>) -> PyResult<$ty> {
            let data = data.as_slice().map_err(value_error)?;
            if data.is_empty() {
                return Err(value_error("input data is empty"));
            }
            Ok($kernel(data))
        }
    };
}

reduction_fn!(reduce_sum_f64, "_reduce_sum_f64", f64, reduction::sum_f64);
reduction_fn!(
    reduce_mean_f64,
    "_reduce_mean_f64",
    f64,
    reduction::mean_f64
);
reduction_fn!(reduce_min_f64, "_reduce_min_f64", f64, reduction::min_f64);
reduction_fn!(reduce_max_f64, "_reduce_max_f64", f64, reduction::max_f64);
reduction_fn!(
    reduce_stddev_f64,
    "_reduce_stddev_f64",
    f64,
    reduction::stddev_f64
);
reduction_fn!(reduce_sum_f32, "_reduce_sum_f32", f32, reduction::sum_f32);
reduction_fn!(
    reduce_mean_f32,
    "_reduce_mean_f32",
    f32,
    reduction::mean_f32
);
reduction_fn!(reduce_min_f32, "_reduce_min_f32", f32, reduction::min_f32);
reduction_fn!(reduce_max_f32, "_reduce_max_f32", f32, reduction::max_f32);
reduction_fn!(
    reduce_stddev_f32,
    "_reduce_stddev_f32",
    f32,
    reduction::stddev_f32
);

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(fast_sma, m)?)?;
    m.add_function(wrap_pyfunction!(fast_sma_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_sma_f32, m)?)?;
    m.add_function(wrap_pyfunction!(fast_sma_f32_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ema, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ema_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ema_f32, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ema_f32_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_wma, m)?)?;
    m.add_function(wrap_pyfunction!(fast_wma_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_obv, m)?)?;
    m.add_function(wrap_pyfunction!(fast_obv_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_vwap, m)?)?;
    m.add_function(wrap_pyfunction!(fast_vwap_into, m)?)?;
    m.add_function(wrap_pyfunction!(fast_mom, m)?)?;
    m.add_function(wrap_pyfunction!(fast_mom10, m)?)?;
    m.add_function(wrap_pyfunction!(fast_mom_public, m)?)?;
    m.add_function(wrap_pyfunction!(fast_rocp, m)?)?;
    m.add_function(wrap_pyfunction!(fast_rocr, m)?)?;
    m.add_function(wrap_pyfunction!(fast_rocr100, m)?)?;
    m.add_function(wrap_pyfunction!(fast_unary_period, m)?)?;
    m.add_function(wrap_pyfunction!(fast_unary_period_scale, m)?)?;
    m.add_function(wrap_pyfunction!(fast_kama, m)?)?;
    m.add_function(wrap_pyfunction!(fast_binary_period, m)?)?;
    m.add_function(wrap_pyfunction!(fast_hlc_period, m)?)?;
    m.add_function(wrap_pyfunction!(fast_trange, m)?)?;
    m.add_function(wrap_pyfunction!(fast_mfi, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ad, m)?)?;
    m.add_function(wrap_pyfunction!(fast_adosc, m)?)?;
    m.add_function(wrap_pyfunction!(fast_bop, m)?)?;
    m.add_function(wrap_pyfunction!(fast_price_transform, m)?)?;
    m.add_function(wrap_pyfunction!(fast_apo, m)?)?;
    m.add_function(wrap_pyfunction!(fast_dx, m)?)?;
    m.add_function(wrap_pyfunction!(fast_aroon, m)?)?;
    m.add_function(wrap_pyfunction!(fast_trix, m)?)?;
    m.add_function(wrap_pyfunction!(fast_t3, m)?)?;
    m.add_function(wrap_pyfunction!(fast_tsf, m)?)?;
    m.add_function(wrap_pyfunction!(fast_beta, m)?)?;
    m.add_function(wrap_pyfunction!(fast_mama, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ht_dcperiod, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ht_dcphase, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ht_phasor, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ht_sine, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ht_trendline, m)?)?;
    m.add_function(wrap_pyfunction!(fast_ht_trendmode, m)?)?;
    m.add_function(wrap_pyfunction!(fast_bbands, m)?)?;
    m.add_function(wrap_pyfunction!(fast_sar, m)?)?;
    m.add_function(wrap_pyfunction!(fast_sar_public, m)?)?;
    m.add_function(wrap_pyfunction!(fast_macd, m)?)?;
    m.add_function(wrap_pyfunction!(fast_stoch, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_sum_f64, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_mean_f64, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_min_f64, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_max_f64, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_stddev_f64, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_sum_f32, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_mean_f32, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_min_f32, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_max_f32, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_stddev_f32, m)?)?;
    Ok(())
}
