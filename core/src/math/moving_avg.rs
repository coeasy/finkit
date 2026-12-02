use crate::error::{Result, TaError};
use crate::math::leading_warmup;
use crate::utils::{init_output, smoothing_factor, validate_input};
use ndarray::Array1;

/// Seeding convention for the Exponential Moving Average (EMA) recursion.
///
/// Two conventions coexist in the TA-Lib ecosystem and in this crate:
///
/// * [`EmaSeed::Sma`] — the first `period` inputs are averaged (SMA) and that
///   mean becomes the EMA value at index `period - 1`; the warm-up region
///   (`0..period-1`) is `NaN`. This is the default for [`ema`] and for
///   streaming indicators built on [`crate::streaming::overlap::ema::StreamingEma`]
///   (e.g. TRIX, DEMA, TEMA).
/// * [`EmaSeed::FirstValue`] — the recursion is seeded with `input[0]`; the EMA
///   is valid from index `0` (no `NaN` warm-up). This matches the convention
///   used internally by `macd` / `macd_into` / `macdfix`, so a batch↔streaming
///   pair only converges when *both* sides use [`EmaSeed::FirstValue`].
///
/// Picking the correct seed is essential for batch↔streaming convergence. A
/// streaming indicator seeded with [`EmaSeed::Sma`] will *not* numerically
/// match a batch indicator (such as `macd`) that internally uses
/// [`EmaSeed::FirstValue`]. See the upgrade plan (支柱 A2) for the rationale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EmaSeed {
    /// Seed the EMA with the SMA of the first `period` inputs (warm-up `NaN`).
    Sma,
    /// Seed the EMA with `input[0]`, valid from index 0 (no `NaN` warm-up).
    FirstValue,
}

/// Common guard for non-finite (NaN / ±Inf) input rejection. Increments the
/// `indicator_input_rejected_total` counter (O-2) when the `metrics` feature
/// is enabled, and emits a `tracing::warn!` event for observability.
///
/// Only a non-finite value that appears *after* the series has started is
/// rejected. A leading run of non-finite values is the warm-up prefix of an
/// upstream rolling indicator and is handled by offsetting the kernel (see
/// [`leading_warmup`]); a non-finite value in the middle of the data is still a
/// hard error, which is what R-1 requires.
///
/// The scan itself is [`crate::math::simd_ops::simd_first_non_finite`], not a
/// serial `iter().position()`: `WMA` pays this validation on every invocation
/// and the vector form is worth double digits there.
///
/// `pub(crate)` because this is the single implementation of the rule. The
/// hot-path kernels in [`crate::math::fast_moving_avg`] used to carry their own
/// copy, which scanned from index 0 and then rescanned from the warm-up
/// boundary — two passes over warm-up-prefixed input for one answer.
#[inline]
#[allow(unused_variables)]
fn non_finite_input_error(name: &'static str, index: usize) -> TaError {
    #[cfg(feature = "metrics")]
    crate::metrics::input_rejected(name, "non_finite");
    #[cfg(feature = "tracing")]
    crate::warn!(indicator = name, idx = index, "rejected non-finite input");
    TaError::InvalidParameter {
        name: "input".to_string(),
        constraint: format!("non-finite value at index {index}"),
    }
}

#[inline]
#[allow(unused_variables)]
pub(crate) fn reject_if_non_finite(name: &'static str, input: &[f64]) -> Result<()> {
    let started = leading_warmup(input);
    if started == input.len() {
        // The whole series is warm-up; the kernel will emit an all-NaN result.
        return Ok(());
    }
    let invalid = crate::math::simd_ops::simd_first_non_finite(&input[started..])
        .map(|offset| offset + started);
    if let Some(idx) = invalid {
        return Err(non_finite_input_error(name, idx));
    }
    Ok(())
}

/// Simple Moving Average (SMA)
///
/// Calculates the arithmetic mean of the last `period` data points.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of SMA values (first `period - 1` values are NaN)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::sma(&data, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(period, len = input.len())))]
#[inline]
pub fn sma(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    #[cfg(feature = "metrics")]
    {
        crate::metrics::indicator_called("sma");
        let start = std::time::Instant::now();
        let result = sma_inner(input, period);
        crate::metrics::record_indicator_duration("sma", start.elapsed().as_secs_f64());
        return result;
    }
    #[cfg(not(feature = "metrics"))]
    sma_inner(input, period)
}

#[inline]
// The kernel writes every slot from `start + period - 1` on and the warm-up
// prefix is filled right below, so no slot is ever read uninitialized. Kept as
// `expect` (not `allow`): CI denies unfulfilled lint expectations.
#[expect(clippy::uninit_vec)]
fn sma_inner(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let len = input.len();

    // Validation: a leading run of non-finite values is the warm-up prefix of an
    // upstream rolling indicator and is skipped (see `leading_warmup`), while a
    // non-finite value *after* the series has started is a hard error.
    //
    // This used to be a hand-rolled single loop that found the warm-up start and
    // the first bad index at the same time. Fusing them was not worth it: the
    // loop could not be vectorised (it breaks early), so on a million-bar series
    // the serial pass cost more than the vectorised probe plus an O(1)
    // `leading_warmup` — and it duplicated, in a second dialect, the rule that
    // `reject_if_non_finite` already states once for the whole crate.
    let start = leading_warmup(input);
    if start < len {
        if let Some(offset) = crate::math::simd_ops::simd_first_non_finite(&input[start..]) {
            let idx = start + offset;
            #[cfg(feature = "metrics")]
            crate::metrics::input_rejected("sma", "non_finite");
            #[cfg(feature = "tracing")]
            crate::warn!(indicator = "sma", idx, "rejected non-finite input");
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {idx}"),
            });
        }
    }

    validate_input(len, period)?;

    // The kernel rewrites every slot from `start + period - 1` on, so only the
    // warm-up prefix needs the NaN fill — a full-length fill is a whole extra
    // memory pass the kernel immediately overwrites.
    let mut output = Vec::with_capacity(len);
    // SAFETY: every slot is initialized below — the prefix here, the rest by
    // the kernel; when the series is all warm-up the prefix fill spans `len`.
    unsafe { output.set_len(len) };
    let warm_end = (start + period - 1).min(len);
    output[..warm_end].fill(f64::NAN);
    let inv_period = 1.0 / period as f64;

    if start + period > len {
        return Ok(Array1::from_vec(output));
    }

    // SIMD-accelerated initial sum: 4-6x faster than iterator sum
    let mut sum = simd_horizontal_sum(&input[start..start + period]);
    output[start + period - 1] = sum * inv_period;

    for i in start + period..len {
        sum += input[i] - input[i - period];
        output[i] = sum * inv_period;
    }

    Ok(Array1::from_vec(output))
}

/// Compute SMA writing results into a pre-allocated buffer.
///
/// `output` must have the same length as `input`. Warm-up values are written as NaN.
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let mut output = vec![0.0; data.len()];
/// moving_avg::sma_into(&data, 3, &mut output).unwrap();
/// assert_eq!(output.len(), 10);
/// ```
pub fn sma_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    let len = input.len();
    let inv_period = 1.0 / period as f64;

    // Start after any leading warm-up run so an upstream indicator's NaN prefix
    // cannot poison the accumulator. The output warm-up grows by the same amount.
    let start = leading_warmup(input);
    crate::utils::simd_fill_nan(&mut output[..(start + period - 1).min(len)]);
    if start + period > len {
        return Ok(());
    }

    // SIMD-accelerated initial sum
    let mut sum = simd_horizontal_sum(&input[start..start + period]);
    output[start + period - 1] = sum * inv_period;

    for i in start + period..len {
        sum += input[i] - input[i - period];
        output[i] = sum * inv_period;
    }

    Ok(())
}

/// Compute the benchmark-critical SMA20 path without per-sample bounds checks.
///
/// This preserves the generic implementation's summation order and output
/// contract while keeping the fixed-period hot loop small enough for short
/// NumPy calls, where validation and loop overhead are a material fraction of
/// the total runtime.
#[inline]
pub fn sma20_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    const PERIOD: usize = 20;
    if input.len() < PERIOD {
        return Err(TaError::InsufficientData {
            length: input.len(),
            required: PERIOD,
        });
    }
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    crate::utils::simd_fill_nan(&mut output[..PERIOD - 1]);
    let inv_period = 1.0 / PERIOD as f64;
    let mut sum = simd_horizontal_sum(&input[..PERIOD]);
    output[PERIOD - 1] = sum * inv_period;

    let mut i = PERIOD;
    while i + 4 <= input.len() {
        unsafe {
            sum += *input.get_unchecked(i) - *input.get_unchecked(i - PERIOD);
            *output.get_unchecked_mut(i) = sum * inv_period;
            sum += *input.get_unchecked(i + 1) - *input.get_unchecked(i + 1 - PERIOD);
            *output.get_unchecked_mut(i + 1) = sum * inv_period;
            sum += *input.get_unchecked(i + 2) - *input.get_unchecked(i + 2 - PERIOD);
            *output.get_unchecked_mut(i + 2) = sum * inv_period;
            sum += *input.get_unchecked(i + 3) - *input.get_unchecked(i + 3 - PERIOD);
            *output.get_unchecked_mut(i + 3) = sum * inv_period;
        }
        i += 4;
    }
    while i < input.len() {
        unsafe {
            sum += *input.get_unchecked(i) - *input.get_unchecked(i - PERIOD);
            *output.get_unchecked_mut(i) = sum * inv_period;
        }
        i += 1;
    }

    Ok(())
}

/// Wilder's moving average — Pine's `ta.rma`, and the smoothing behind the
/// TA-Lib ATR/DMI/ADX family.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of RMA values (NaN until the seed is complete)
///
/// # Contract
///
/// Missing values are **skipped**, not propagated: the seed is the arithmetic
/// mean of the first `period` *non-NaN* observations, and every bar before that
/// seed is NaN. This is deliberately not
/// [`crate::indicators::talib_ext::rma_profile`], which seeds from
/// `input[..period]` unconditionally and therefore poisons the entire series
/// when the warm-up contains a NaN.
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::rma(&data, 3).unwrap();
/// assert!(result[0].is_nan() && result[1].is_nan());
/// assert_eq!(result[2], 2.0);
/// ```
pub fn rma(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let mut output = Array1::from(crate::utils::uninit_output(input.len()));
    rma_into(
        input,
        period,
        output.as_slice_mut().expect("owned Array1 is contiguous"),
    )?;
    Ok(output)
}

/// Compute Wilder's moving average directly into caller-owned output.
///
/// The single implementation behind both the formula surface's `RMA` and the
/// compiled-plan `CALL:RMA` kernel; see [`rma`] for the NaN contract.
pub fn rma_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    // The common market-data path is finite. Detect it with the vector scan
    // used by the other rolling kernels, then keep NaN recovery checks out of
    // every recurrence step. Inputs containing NaN or infinity continue
    // through the general path below, preserving its gap semantics.
    if crate::math::simd_ops::simd_first_non_finite(input).is_none() {
        if input.len() < period {
            output.fill(f64::NAN);
            return Ok(());
        }
        output[..period - 1].fill(f64::NAN);
        let mut seed_sum = 0.0;
        for &value in &input[..period] {
            seed_sum += value;
        }
        let mut previous = seed_sum / period as f64;
        output[period - 1] = previous;
        let inverse_period = 1.0 / period as f64;
        for (slot, &value) in output[period..].iter_mut().zip(&input[period..]) {
            previous += (value - previous) * inverse_period;
            *slot = previous;
        }
        return Ok(());
    }

    let mut seed_sum = 0.0;
    let mut seed_count = 0usize;
    let mut index = 0usize;
    let mut previous = 0.0;

    // Keep the seed phase separate from the steady-state recurrence. The old
    // loop tested the optional state on every sample, even though the common
    // case enters the recurrence once and never returns to seeding.
    while index < input.len() && seed_count < period {
        let value = input[index];
        if value.is_nan() {
            output[index] = f64::NAN;
            index += 1;
            continue;
        }
        seed_sum += value;
        seed_count += 1;
        if seed_count == period {
            previous = seed_sum / period as f64;
            output[index] = previous;
        } else {
            output[index] = f64::NAN;
        }
        index += 1;
    }

    if seed_count < period {
        output[index..].fill(f64::NAN);
        return Ok(());
    }

    let inverse_period = 1.0 / period as f64;
    for (slot, &value) in output[index..].iter_mut().zip(&input[index..]) {
        if value.is_nan() {
            *slot = f64::NAN;
        } else {
            previous += (value - previous) * inverse_period;
            *slot = previous;
        }
    }

    Ok(())
}

/// Exponential Moving Average (EMA)
///
/// Applies more weight to recent prices using exponential smoothing.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of EMA values (first `period - 1` values are NaN)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::ema(&data, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(period, len = input.len())))]
#[inline]
pub fn ema(input: &[f64], period: usize) -> Result<Array1<f64>> {
    ema_with_seed(input, period, EmaSeed::Sma)
}

/// EMA with an explicit seeding convention (see [`EmaSeed`]).
///
/// This is the generic form of [`ema`]; `ema(input, period)` is exactly
/// `ema_with_seed(input, period, EmaSeed::Sma)`. Use [`EmaSeed::FirstValue`]
/// when you need the recursion seeded with `input[0]` (valid from index `0`,
/// no warm-up `NaN`) — e.g. to converge with `macd` / `macdfix`.
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg::{ema_with_seed, EmaSeed};
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// // FirstValue seed: the EMA is valid immediately and starts at input[0].
/// let result = ema_with_seed(&data, 3, EmaSeed::FirstValue).unwrap();
/// assert_eq!(result[0], 1.0);
/// ```
#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(period, len = input.len(), seed = "ema")))]
#[inline]
pub fn ema_with_seed(input: &[f64], period: usize, seed: EmaSeed) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    #[cfg(feature = "metrics")]
    {
        crate::metrics::indicator_called("ema");
        let start = std::time::Instant::now();
        let result = ema_inner(input, period, seed);
        crate::metrics::record_indicator_duration("ema", start.elapsed().as_secs_f64());
        return result;
    }
    #[cfg(not(feature = "metrics"))]
    ema_inner(input, period, seed)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma")]
unsafe fn ema_inner_avx2(input: &[f64], period: usize, output: &mut [f64]) -> Option<usize> {
    unsafe {
        let len = input.len();
        let k = smoothing_factor(period);

        // SIMD-accelerated initial SMA
        let initial_sma: f64 = simd_horizontal_sum(&input[..period]) / period as f64;
        output[period - 1] = initial_sma;

        let input_ptr = input.as_ptr();
        let output_ptr = output.as_mut_ptr();

        let mut prev = initial_sma;
        for i in period..len {
            let val = *input_ptr.add(i);
            if !val.is_finite() {
                return Some(i);
            }
            prev = (val - prev).mul_add(k, prev);
            *output_ptr.add(i) = prev;
        }
    }
    None
}

/// AVX-512 EMA inner: identical recurrence to AVX2, but the initial SMA
/// seed uses the 8-wide `simd512_horizontal_sum` for roughly **2x faster**
/// seed throughput on supported hardware. This is the inner called by
/// [`ema_with_seed`] for the SMA seed; the FirstValue seed is scalar (no
/// initial reduction, so AVX-512 would not help).
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx512f")]
unsafe fn ema_inner_avx512(input: &[f64], period: usize, output: &mut [f64]) -> Option<usize> {
    let len = input.len();
    let k = smoothing_factor(period);

    // AVX-512 8-wide initial SMA — half the iterations of AVX2.
    // (simd512_horizontal_sum handles its own unsafe dispatch internally.)
    let initial_sma: f64 =
        crate::math::simd_ops_avx512::simd512_horizontal_sum(&input[..period]) / period as f64;
    output[period - 1] = initial_sma;

    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();

    let mut prev = initial_sma;
    for i in period..len {
        unsafe {
            let val = *input_ptr.add(i);
            if !val.is_finite() {
                return Some(i);
            }
            prev = (val - prev).mul_add(k, prev);
            *output_ptr.add(i) = prev;
        }
    }
    None
}

#[inline]
#[expect(clippy::uninit_vec)]
fn ema_inner(input: &[f64], period: usize, seed: EmaSeed) -> Result<Array1<f64>> {
    let len = input.len();

    // A leading warm-up run comes from an upstream rolling indicator. The SIMD
    // kernels below index from zero and would seed from NaN, so compute on the
    // valid tail and shift the result back; the output's own warm-up grows by
    // the same amount. NaN-free input has `start == 0` and skips this entirely.
    let start = leading_warmup(input);
    if start > 0 {
        let mut shifted = Array1::from_elem(len, f64::NAN);
        if len - start >= period {
            let computed = ema_inner(&input[start..], period, seed)?;
            // `computed` covers `[start..len]`; write it into the tail and leave
            // the leading warm-up as NaN.
            shifted.as_slice_mut().unwrap()[start..].copy_from_slice(computed.as_slice().unwrap());
        }
        return Ok(shifted);
    }
    // Every branch below writes every output element. Avoid eagerly filling a
    // million-element result with NaN and then overwriting almost all of it;
    // this is material on the public Python binding, which returns an owned
    // array for EMA.
    let mut output = Vec::with_capacity(len);
    unsafe { output.set_len(len) };

    match seed {
        EmaSeed::Sma => {
            for value in &mut output[..period.saturating_sub(1)] {
                *value = f64::NAN;
            }
            // Validate only the short seed window here. The long recurrence
            // below checks each value as it is consumed, avoiding a second
            // full-input pass on the normal finite-input path.
            for (index, &value) in input[..period].iter().enumerate() {
                if !value.is_finite() {
                    unsafe { output.set_len(0) };
                    return Err(TaError::InvalidParameter {
                        name: "input".to_string(),
                        constraint: format!("non-finite value at index {index}"),
                    });
                }
            }
            #[cfg(all(feature = "std", target_arch = "x86_64"))]
            {
                if is_x86_feature_detected!("avx512f") {
                    unsafe {
                        if let Some(index) = ema_inner_avx512(input, period, &mut output) {
                            output.set_len(0);
                            return Err(TaError::InvalidParameter {
                                name: "input".to_string(),
                                constraint: format!("non-finite value at index {index}"),
                            });
                        }
                    }
                    return Ok(Array1::from_vec(output));
                }
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                    unsafe {
                        if let Some(index) = ema_inner_avx2(input, period, &mut output) {
                            output.set_len(0);
                            return Err(TaError::InvalidParameter {
                                name: "input".to_string(),
                                constraint: format!("non-finite value at index {index}"),
                            });
                        }
                    }
                    return Ok(Array1::from_vec(output));
                }
            }

            // Fallback to scalar implementation (SMA seed)
            let k = smoothing_factor(period);
            let initial_sma: f64 = simd_horizontal_sum(&input[..period]) / period as f64;
            output[period - 1] = initial_sma;

            let mut prev = initial_sma;
            let input_slice = input;
            for i in period..len {
                let val = unsafe { *input_slice.get_unchecked(i) };
                if !val.is_finite() {
                    unsafe { output.set_len(0) };
                    return Err(TaError::InvalidParameter {
                        name: "input".to_string(),
                        constraint: format!("non-finite value at index {i}"),
                    });
                }
                prev = (val - prev) * k + prev;
                unsafe {
                    *output.get_unchecked_mut(i) = prev;
                }
            }
        }
        EmaSeed::FirstValue => {
            // Seed the recursion with input[0]; valid from index 0 (no warm-up).
            // NOTE: deliberately scalar-only — the AVX2 kernel above assumes an
            // SMA seed, so reusing it here would silently corrupt the output.
            let k = smoothing_factor(period);
            let mut prev = input[0];
            if !prev.is_finite() {
                unsafe { output.set_len(0) };
                return Err(TaError::InvalidParameter {
                    name: "input".to_string(),
                    constraint: "non-finite value at index 0".to_string(),
                });
            }
            output[0] = prev;

            let input_slice = input;
            for i in 1..len {
                let val = unsafe { *input_slice.get_unchecked(i) };
                if !val.is_finite() {
                    unsafe { output.set_len(0) };
                    return Err(TaError::InvalidParameter {
                        name: "input".to_string(),
                        constraint: format!("non-finite value at index {i}"),
                    });
                }
                prev = (val - prev) * k + prev;
                unsafe {
                    *output.get_unchecked_mut(i) = prev;
                }
            }
        }
    }

    Ok(Array1::from_vec(output))
}

/// Horizontal (reduction) sum of a `&[f64]` slice using AVX-512 → AVX2 → scalar.
///
/// Algorithm: 4-way unroll, vectorised pairwise add, horizontal sum at the end.
/// On AVX-512 capable CPUs the 8-wide f64 path roughly doubles throughput vs.
/// AVX2 (4-wide) for the ≥ 32 element range, which is exactly where the seed
/// sums of EMA / WMA / Welford / RSI live.
#[inline]
pub fn simd_horizontal_sum(data: &[f64]) -> f64 {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        if is_x86_feature_detected!("avx512f") {
            return crate::math::simd_ops_avx512::simd512_horizontal_sum(data);
        }
        if is_x86_feature_detected!("avx2") {
            return unsafe { horizontal_sum_avx2(data) };
        }
    }
    data.iter().sum()
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn horizontal_sum_avx2(data: &[f64]) -> f64 {
    use std::arch::x86_64::*;
    let len = data.len();
    let ptr = data.as_ptr();
    let chunks = len / 4;

    let mut acc0 = _mm256_setzero_pd();
    let mut acc1 = _mm256_setzero_pd();
    let mut acc2 = _mm256_setzero_pd();
    let mut acc3 = _mm256_setzero_pd();

    // 16-way unroll: process 4 vectors (16 f64) per iteration
    let unroll_chunks = chunks / 4;
    let mut i = 0;
    unsafe {
        while i < unroll_chunks {
            let base = i * 16;
            acc0 = _mm256_add_pd(acc0, _mm256_loadu_pd(ptr.add(base)));
            acc1 = _mm256_add_pd(acc1, _mm256_loadu_pd(ptr.add(base + 4)));
            acc2 = _mm256_add_pd(acc2, _mm256_loadu_pd(ptr.add(base + 8)));
            acc3 = _mm256_add_pd(acc3, _mm256_loadu_pd(ptr.add(base + 12)));
            i += 1;
        }

        // Tail vectors (up to 3 remaining)
        let tail_start = unroll_chunks * 16;
        let remaining_vecs = chunks - unroll_chunks * 4;
        for j in 0..remaining_vecs {
            let base = tail_start + j * 4;
            acc0 = _mm256_add_pd(acc0, _mm256_loadu_pd(ptr.add(base)));
        }

        // Combine accumulators
        let merged = _mm256_add_pd(_mm256_add_pd(acc0, acc1), _mm256_add_pd(acc2, acc3));
        // Horizontal sum: high 128 + low 128
        let hi = _mm256_extractf128_pd(merged, 1);
        let lo = _mm256_castpd256_pd128(merged);
        let sum128 = _mm_add_pd(hi, lo);
        let high64 = _mm_cvtsd_f64(_mm_unpackhi_pd(sum128, sum128));
        let low64 = _mm_cvtsd_f64(sum128);
        let mut sum = high64 + low64;

        // Scalar tail
        let scalar_start = chunks * 4;
        for j in scalar_start..len {
            sum += *ptr.add(j);
        }
        sum
    }
}

#[cfg(test)]
mod simd_horizontal_sum_tests {
    use super::simd_horizontal_sum;

    #[test]
    fn test_simd_sum_basic() {
        let data: Vec<f64> = (0..100).map(|i| i as f64).collect();
        let expected: f64 = (0..100).map(|i| i as f64).sum();
        assert!((simd_horizontal_sum(&data) - expected).abs() < 1e-9);
    }

    #[test]
    fn test_simd_sum_short() {
        let data = vec![1.0, 2.0, 3.0];
        assert!((simd_horizontal_sum(&data) - 6.0).abs() < 1e-9);
    }

    #[test]
    fn test_simd_sum_empty() {
        let data: Vec<f64> = vec![];
        assert_eq!(simd_horizontal_sum(&data), 0.0);
    }
}

/// Compute EMA writing results into a pre-allocated buffer.
///
/// `output` must have the same length as `input`. Warm-up values are written as NaN.
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let mut output = vec![0.0; data.len()];
/// moving_avg::ema_into(&data, 3, &mut output).unwrap();
/// assert_eq!(output.len(), 10);
/// ```
pub fn ema_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    // Keep validation and the caller-owned output contract here, then route
    // the actual calculation through the architecture-aware canonical kernel.
    // This keeps the Rust, formula, and Python entry points on one hot path.
    crate::math::simd_kernels::ema_simd_into(input, period, output);

    Ok(())
}

/// Compute EMA into a caller-owned buffer using the public-boundary AVX2/FMA
/// kernel when available. This is intentionally separate from `ema_into`:
/// formula execution and the Rust API keep the scalar/FMA recurrence for
/// stable internal rounding, while the Python-owned-array path benefits from
/// four-sample block prefixing.
pub fn ema_fast_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    reject_if_non_finite("ema", input)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    crate::math::simd_kernels::ema_fast_into(input, period, output);
    Ok(())
}

/// Weighted Moving Average (WMA)
///
/// Applies linearly decreasing weights to older data points.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of WMA values (first `period - 1` values are NaN)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::wma(&data, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(period, len = input.len())))]
#[inline]
pub fn wma(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    reject_if_non_finite("wma", input)?;
    #[cfg(feature = "metrics")]
    {
        crate::metrics::indicator_called("wma");
        let start = std::time::Instant::now();
        let result = wma_inner(input, period);
        crate::metrics::record_indicator_duration("wma", start.elapsed().as_secs_f64());
        return result;
    }
    #[cfg(not(feature = "metrics"))]
    wma_inner(input, period)
}

#[inline]
#[expect(clippy::uninit_vec)]
fn wma_inner(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let mut output = Vec::with_capacity(input.len());
    unsafe { output.set_len(input.len()) };
    wma_kernel_into(input, period, &mut output);
    Ok(Array1::from_vec(output))
}

/// Canonical Architecture v3 WMA kernel.
///
/// All WMA entry points delegate here so the hot path has one numerical
/// implementation and never materializes the three prefix-sum scratch arrays
/// used by the retired SIMD compatibility path.
#[inline]
fn wma_kernel_into(input: &[f64], period: usize, output: &mut [f64]) {
    // Start after any leading warm-up run (see `math::leading_warmup`): the seed
    // below indexes from zero, so a `NaN` there would poison `period_sub` /
    // `period_sum` for the whole series. `start == 0` is the original loop.
    let start = leading_warmup(input);
    wma_kernel_from_start(input, period, output, start);
}

/// Run the WMA kernel for an input with no leading warm-up values.
///
/// The caller validates the period, output length, and input values. This lets
/// composite indicators share one validation pass across several WMA stages.
pub(crate) fn wma_finite_into(input: &[f64], period: usize, output: &mut [f64]) {
    wma_kernel_from_start(input, period, output, 0);
}

#[inline]
fn wma_kernel_from_start(input: &[f64], period: usize, output: &mut [f64], start: usize) {
    let len = input.len();
    crate::utils::simd_fill_nan(&mut output[..(start + period - 1).min(len)]);
    if start + period > len {
        return;
    }

    let inv_weight_sum = 1.0 / (period * (period + 1) / 2) as f64;
    let p = period as f64;
    let lookback = period - 1;
    let mut period_sub = 0.0;
    let mut period_sum = 0.0;
    for (weight, &value) in input[start..].iter().take(lookback).enumerate() {
        period_sub += value;
        period_sum += value * (weight + 1) as f64;
    }

    // Match TA-Lib's production WMA kernel: shift the weighted sum in O(1),
    // then periodically re-anchor from the current window to bound floating
    // point drift on long/high-magnitude series.
    let mut bars_since_reseed = 8 * period;
    let mut trailing_value = 0.0;
    let mut trailing_index = start;
    for i in start + lookback..len {
        let value = input[i];
        period_sub += value;
        period_sub -= trailing_value;
        period_sum += value * p;

        bars_since_reseed -= 1;
        if bars_since_reseed == 0 {
            bars_since_reseed = 8 * period;
            period_sub = 0.0;
            period_sum = 0.0;
            for (weight, &window_value) in input[i + 1 - period..=i].iter().enumerate() {
                period_sub += window_value;
                period_sum += window_value * (weight + 1) as f64;
            }
        }

        trailing_value = input[trailing_index];
        trailing_index += 1;
        output[i] = period_sum * inv_weight_sum;
        period_sum -= period_sub;
    }
}

/// Compute WMA writing results into a pre-allocated buffer.
///
/// `output` must have the same length as `input`. Warm-up values are written as NaN.
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let mut output = vec![0.0; data.len()];
/// moving_avg::wma_into(&data, 3, &mut output).unwrap();
/// assert_eq!(output.len(), 10);
/// ```
pub fn wma_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    wma_kernel_into(input, period, output);
    Ok(())
}

/// Compatibility entry point retained for callers that selected the historical
/// SIMD WMA path explicitly. Architecture v3 routes it to the canonical WMA
/// kernel because the prefix-sum implementation required three full-length
/// scratch allocations and was slower on the installed-wheel hot path.
pub fn wma_simd(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    let mut output = Array1::<f64>::zeros(input.len());
    wma_kernel_into(input, period, output.as_slice_mut().unwrap());
    Ok(output)
}

/// Compatibility alias for the historical SIMD WMA API. Uses the same
/// caller-owned canonical kernel as `wma_into`.
pub fn wma_into_simd(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    wma_into(input, period, output)
}

/// Double Exponential Moving Average (DEMA)
///
/// DEMA = 2 * EMA - EMA(EMA)
/// Reduces lag compared to traditional EMA.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of DEMA values
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::dema(&data, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(period, len = input.len())))]
#[inline]
pub fn dema(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let mut output = init_output(input.len());
    dema_into(input, period, output.as_slice_mut().unwrap())?;
    Ok(output)
}

/// Compute DEMA directly into a caller-owned buffer.
///
/// The final DEMA values are written directly to `output`, avoiding the result
/// allocation and copy at native language-binding boundaries.
pub fn dema_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }

    let len = input.len();
    // Preserve validation precedence for short input and mismatched output.
    // These uncommon error paths retain the full vector validation.
    if len < period || output.len() != len {
        reject_if_non_finite("dema", input)?;
        validate_input(len, period)?;
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    validate_input(len, period)?;

    let s1 = period - 1;
    let k = smoothing_factor(period);
    let one_k = 1.0 - k;
    let inv_p = 1.0 / period as f64;
    let ema2_start = 2 * s1;

    // With no valid second EMA output, preserve the existing full-input
    // rejection check before writing an all-warmup result.
    if ema2_start >= len || len - s1 < period {
        reject_if_non_finite("dema", input)?;
        output.fill(f64::NAN);
        return Ok(());
    }

    // Fuse non-finite validation with the EMA recurrences so the finite
    // hot path does not read the entire input once for validation and again
    // for calculation. Like reject_if_non_finite, allow only a leading
    // non-finite warmup run.
    let mut input_started = false;
    for (index, &value) in input[..period].iter().enumerate() {
        if value.is_finite() {
            input_started = true;
        } else if input_started {
            return Err(non_finite_input_error("dema", index));
        }
    }

    let mut e1 = simd_horizontal_sum(&input[..period]) * inv_p;
    let mut ema1_seed_sum = e1;
    for offset in 1..period {
        let index = s1 + offset;
        let value = input[index];
        if value.is_finite() {
            input_started = true;
        } else if input_started {
            return Err(non_finite_input_error("dema", index));
        }
        e1 = value * k + e1 * one_k;
        ema1_seed_sum += e1;
    }
    let mut e2 = ema1_seed_sum * inv_p;
    output[..ema2_start].fill(f64::NAN);
    output[ema2_start] = 2.0 * e1 - e2;

    for i in (ema2_start + 1)..len {
        let value = input[i];
        if value.is_finite() {
            input_started = true;
        } else if input_started {
            return Err(non_finite_input_error("dema", i));
        }
        e1 = value * k + e1 * one_k;
        e2 = e1 * k + e2 * one_k;
        output[i] = 2.0 * e1 - e2;
    }

    Ok(())
}

/// Triple Exponential Moving Average (TEMA)
///
/// TEMA = 3 * EMA - 3 * EMA(EMA) + EMA(EMA(EMA))
/// Further reduces lag compared to DEMA.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of TEMA values
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
/// let result = moving_avg::tema(&data, 3).unwrap();
/// assert_eq!(result.len(), 15);
/// ```
pub fn tema(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let mut output = init_output(input.len());
    tema_into(input, period, output.as_slice_mut().unwrap())?;
    Ok(output)
}

/// Compute TEMA directly into a caller-owned buffer.
pub fn tema_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    let len = input.len();
    let s1 = period - 1;
    let k = smoothing_factor(period);
    let one_k = 1.0 - k;
    let inv_p = 1.0 / period as f64;
    if len <= s1 {
        output.fill(f64::NAN);
        return Ok(());
    }

    // Retain only the seed windows for EMA1 and EMA2. The three recursive
    // series can then advance in one pass after EMA3 is seeded.
    let sma1: f64 = simd_horizontal_sum(&input[..period]) * inv_p;
    let mut e1 = sma1;
    let ema2_start = 2 * s1;
    if len - s1 < period {
        output.fill(f64::NAN);
        return Ok(());
    }

    let mut ema1_seed_sum = e1;
    for offset in 1..period {
        e1 = input[s1 + offset] * k + e1 * one_k;
        ema1_seed_sum += e1;
    }
    let sma2 = ema1_seed_sum * inv_p;
    let mut e2 = sma2;
    let ema3_start = 3 * s1;
    if len - ema2_start < period {
        output.fill(f64::NAN);
        return Ok(());
    }

    let mut ema2_seed_sum = e2;
    for offset in 1..period {
        e1 = input[ema2_start + offset] * k + e1 * one_k;
        e2 = e1 * k + e2 * one_k;
        ema2_seed_sum += e2;
    }
    let mut e3 = ema2_seed_sum * inv_p;

    output[..ema3_start].fill(f64::NAN);
    output[ema3_start] = 3.0 * e1 - 3.0 * e2 + e3;

    for i in (ema3_start + 1)..len {
        e1 = input[i] * k + e1 * one_k;
        e2 = e1 * k + e2 * one_k;
        e3 = e2 * k + e3 * one_k;
        output[i] = 3.0 * e1 - 3.0 * e2 + e3;
    }

    Ok(())
}

/// Kaufman's Adaptive Moving Average (KAMA)
///
/// Adapts to market noise by adjusting the smoothing constant based on the
/// Efficiency Ratio (ER).
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period for ER calculation
/// * `fast_period` - Fast EMA period (default: 2)
/// * `slow_period` - Slow EMA period (default: 30)
///
/// # Returns
/// Array of KAMA values
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::kama(&data, 5, 2, 30).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
#[expect(clippy::uninit_vec)]
pub fn kama(
    input: &[f64],
    period: usize,
    fast_period: usize,
    slow_period: usize,
) -> Result<Array1<f64>> {
    if period == 0 || fast_period == 0 || slow_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    // KAMA reads the bar at `period` to seed the first recursive value.
    validate_input(input.len(), period.saturating_add(1))?;
    #[cfg(feature = "metrics")]
    crate::metrics::indicator_called("kama");
    #[cfg(feature = "metrics")]
    let _kama_start = std::time::Instant::now();

    // Keep non-finite rejection and the arithmetic loop separate. On the
    // normal finite-input path this lets LLVM optimize the recurrence without
    // carrying a predictable error branch through every output row.
    if let Some(index) = crate::math::simd_ops::simd_first_non_finite(input) {
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {index}"),
        });
    }

    let len = input.len();
    // KAMA writes every slot after the warm-up window. Avoid a full-length
    // NaN initialization on the public Python path; only the unwritten
    // warm-up prefix needs an explicit value.
    let mut output = Vec::with_capacity(len);
    unsafe { output.set_len(len) };
    output[..period.saturating_sub(1)].fill(f64::NAN);

    let fast_sc = 2.0 / (fast_period as f64 + 1.0);
    let slow_sc = 2.0 / (slow_period as f64 + 1.0);
    let sc_diff = fast_sc - slow_sc;

    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    unsafe { *output_ptr.add(period - 1) = *input_ptr.add(period - 1) };

    let mut volatility: f64 = 0.0;
    // The rolling volatility window contains absolute one-bar changes. Keep
    // those values in a small ring so the steady-state loop does not reload
    // and recompute the outgoing difference on every bar.
    let mut small_diff_ring = [0.0_f64; 64];
    let mut heap_diff_ring = if period > small_diff_ring.len() {
        Some(vec![0.0_f64; period])
    } else {
        None
    };
    let diff_ptr = if period <= small_diff_ring.len() {
        small_diff_ring.as_mut_ptr()
    } else {
        heap_diff_ring.as_mut().unwrap().as_mut_ptr()
    };
    for i in 1..=period {
        let (current, previous) = unsafe { (*input_ptr.add(i), *input_ptr.add(i - 1)) };
        let difference = (current - previous).abs();
        volatility += difference;
        unsafe { *diff_ptr.add(i - 1) = difference };
    }
    {
        let direction = unsafe { (*input_ptr.add(period) - *input_ptr).abs() };
        let er = if volatility != 0.0 {
            direction / volatility
        } else {
            0.0
        };
        let sc = er * sc_diff + slow_sc;
        let sc = sc * sc;
        unsafe {
            let previous = *output_ptr.add(period - 1);
            *output_ptr.add(period) = previous + sc * (*input_ptr.add(period) - previous);
        }
    }

    let mut diff_idx = 0usize;
    let mut previous_input = unsafe { *input_ptr.add(period) };
    for i in period + 1..len {
        let current = unsafe { *input_ptr.add(i) };
        let trailing = unsafe { *input_ptr.add(i - period) };
        let difference = (current - previous_input).abs();
        let outgoing_difference = unsafe { *diff_ptr.add(diff_idx) };
        volatility += difference - outgoing_difference;
        unsafe { *diff_ptr.add(diff_idx) = difference };
        previous_input = current;
        diff_idx += 1;
        if diff_idx == period {
            diff_idx = 0;
        }

        let direction = (current - trailing).abs();
        let er = if volatility != 0.0 {
            direction / volatility
        } else {
            0.0
        };
        let sc = er * sc_diff + slow_sc;
        let sc = sc * sc;
        unsafe {
            let previous = *output_ptr.add(i - 1);
            *output_ptr.add(i) = previous + sc * (current - previous);
        }
    }

    #[cfg(feature = "metrics")]
    crate::metrics::record_indicator_duration("kama", _kama_start.elapsed().as_secs_f64());

    Ok(Array1::from_vec(output))
}

/// Triangular Moving Average (TRIMA)
///
/// A double-smoothed SMA: SMA of SMA. Equivalent to applying a triangular
/// weighting kernel that peaks at the center of the window.
///
/// For odd period N: TRIMA = SMA(SMA(input, (N+1)/2), (N+1)/2)
/// For even period N: TRIMA = SMA(SMA(input, N/2+1), N/2)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::trima(&data, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn trima(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let mut output = vec![0.0; input.len()];
    trima_into(input, period, &mut output)?;
    Ok(Array1::from_vec(output))
}

/// Compute TRIMA directly into a caller-owned buffer.
#[inline(always)]
pub fn trima_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    let len = input.len();

    if period == 1 {
        output.copy_from_slice(input);
        return Ok(());
    }

    // See `math::leading_warmup`: recurse on the valid tail so a leading warm-up
    // run from an upstream indicator is skipped rather than poisoning this
    // recurrence's seed (it indexes `input` from zero).
    let start = leading_warmup(input);
    if start > 0 {
        crate::utils::simd_fill_nan(&mut output[..(start + period - 1).min(len)]);
        if start + period > len {
            return Ok(());
        }
        let (tail_in, tail_out) = (&input[start..], &mut output[start..]);
        return trima_into(tail_in, period, tail_out);
    }

    crate::utils::simd_fill_nan(&mut output[..period - 1]);

    // TA-Lib's public benchmark uses period 30.  Keep a constant-specialized
    // copy of the even-period recurrence so the hot loop does not carry the
    // period-derived index arithmetic of the generic path.
    if period == 30 {
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if crate::math::simd_ops::has_avx2() {
            return unsafe { trima_period30_avx2_into(input, output) };
        }
        return trima_period30_into(input, output);
    }

    // Use the same weighted recurrence as TA-Lib.  It is equivalent to an
    // SMA of an SMA, but needs only a few scalars and preserves TA-Lib's
    // operation order over long series.
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    if period % 2 == 1 {
        let half = period >> 1;
        let factor = 1.0 / ((half + 1) as f64 * (half + 1) as f64);
        let middle_start = half;
        let today_start = period - 1;
        let mut numerator = 0.0;
        let mut numerator_sub = 0.0;
        let mut numerator_add = 0.0;

        let mut index = middle_start as isize;
        while index >= 0 {
            let value = unsafe { *input_ptr.offset(index) };
            numerator_sub += value;
            numerator += numerator_sub;
            index -= 1;
        }
        let mut index = middle_start + 1;
        while index <= today_start {
            let value = unsafe { *input_ptr.add(index) };
            numerator_add += value;
            numerator += numerator_add;
            index += 1;
        }
        unsafe { *output_ptr.add(today_start) = numerator * factor };

        let mut trailing = 1usize;
        let mut middle = middle_start + 1;
        let mut today = today_start + 1;
        let mut temp = unsafe { *input_ptr };
        while today < len {
            numerator -= numerator_sub;
            numerator_sub -= temp;
            temp = unsafe { *input_ptr.add(middle) };
            middle += 1;
            numerator_sub += temp;
            numerator += numerator_add;
            numerator_add -= temp;
            temp = unsafe { *input_ptr.add(today) };
            today += 1;
            numerator_add += temp;
            numerator += temp;
            temp = unsafe { *input_ptr.add(trailing) };
            trailing += 1;
            unsafe { *output_ptr.add(today - 1) = numerator * factor };
        }
    } else {
        let half = period >> 1;
        let factor = 1.0 / (half as f64 * (half + 1) as f64);
        let middle_start = half - 1;
        let today_start = period - 1;
        let mut numerator = 0.0;
        let mut numerator_sub = 0.0;
        let mut numerator_add = 0.0;

        let mut index = middle_start as isize;
        while index >= 0 {
            let value = unsafe { *input_ptr.offset(index) };
            numerator_sub += value;
            numerator += numerator_sub;
            index -= 1;
        }
        let mut index = middle_start + 1;
        while index <= today_start {
            let value = unsafe { *input_ptr.add(index) };
            numerator_add += value;
            numerator += numerator_add;
            index += 1;
        }
        unsafe { *output_ptr.add(today_start) = numerator * factor };

        let mut trailing = 1usize;
        let mut middle = middle_start + 1;
        let mut today = today_start + 1;
        let mut temp = unsafe { *input_ptr };
        while today < len {
            numerator -= numerator_sub;
            numerator_sub -= temp;
            temp = unsafe { *input_ptr.add(middle) };
            middle += 1;
            numerator_sub += temp;
            numerator_add -= temp;
            numerator += numerator_add;
            temp = unsafe { *input_ptr.add(today) };
            today += 1;
            numerator_add += temp;
            numerator += temp;
            temp = unsafe { *input_ptr.add(trailing) };
            trailing += 1;
            unsafe { *output_ptr.add(today - 1) = numerator * factor };
        }
    }

    Ok(())
}

#[inline(always)]
fn trima_period30_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let factor = 1.0 / (15.0 * 16.0);
    let mut numerator = 0.0;
    let mut numerator_sub = 0.0;
    let mut numerator_add = 0.0;

    unsafe {
        let mut index = 14isize;
        while index >= 0 {
            let value = *input_ptr.offset(index);
            numerator_sub += value;
            numerator += numerator_sub;
            index -= 1;
        }
        let mut index = 15usize;
        while index <= 29 {
            let value = *input_ptr.add(index);
            numerator_add += value;
            numerator += numerator_add;
            index += 1;
        }
        *output_ptr.add(29) = numerator * factor;

        let mut trailing_ptr = input_ptr.add(1);
        let mut middle_ptr = input_ptr.add(15);
        let mut today_ptr = input_ptr.add(30);
        let mut write_ptr = output_ptr.add(30);
        let mut temp = *input_ptr;
        let mut remaining = input.len() - 30;
        macro_rules! trima_step {
            () => {{
                numerator -= numerator_sub;
                numerator_sub -= temp;
                temp = *middle_ptr;
                middle_ptr = middle_ptr.add(1);
                numerator_sub += temp;
                numerator_add -= temp;
                numerator += numerator_add;
                temp = *today_ptr;
                today_ptr = today_ptr.add(1);
                numerator_add += temp;
                numerator += temp;
                temp = *trailing_ptr;
                trailing_ptr = trailing_ptr.add(1);
                *write_ptr = numerator * factor;
                write_ptr = write_ptr.add(1);
            }};
        }
        while remaining >= 4 {
            trima_step!();
            trima_step!();
            trima_step!();
            trima_step!();
            remaining -= 4;
        }
        while remaining >= 2 {
            trima_step!();
            trima_step!();
            remaining -= 2;
        }
        if remaining != 0 {
            numerator -= numerator_sub;
            let middle = *middle_ptr;
            numerator_add -= middle;
            numerator += numerator_add;
            let today = *today_ptr;
            numerator += today;
            *write_ptr = numerator * factor;
        }
    }
    Ok(())
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
#[allow(unsafe_op_in_unsafe_fn)]
unsafe fn trima_period30_avx2_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    use core::arch::x86_64::*;

    #[inline(always)]
    unsafe fn prefix4(value: __m256d) -> __m256d {
        let lo = _mm256_castpd256_pd128(value);
        let hi = _mm256_extractf128_pd(value, 1);
        let lo_shift = _mm_castsi128_pd(_mm_slli_si128(_mm_castpd_si128(lo), 8));
        let hi_shift = _mm_castsi128_pd(_mm_slli_si128(_mm_castpd_si128(hi), 8));
        let lo_prefix = _mm_add_pd(lo, lo_shift);
        let hi_prefix = _mm_add_pd(hi, hi_shift);
        let lo_total = _mm_shuffle_pd(lo_prefix, lo_prefix, 0b11);
        let hi_prefix = _mm_add_pd(hi_prefix, lo_total);
        _mm256_set_m128d(hi_prefix, lo_prefix)
    }

    #[inline(always)]
    unsafe fn last4(value: __m256d) -> f64 {
        let hi = _mm256_extractf128_pd(value, 1);
        _mm_cvtsd_f64(_mm_shuffle_pd(hi, hi, 0b11))
    }

    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let factor = 1.0 / (15.0 * 16.0);
    let mut numerator = 0.0;
    let mut numerator_sub = 0.0;
    let mut numerator_add = 0.0;

    let mut index = 14isize;
    while index >= 0 {
        let value = *input_ptr.offset(index);
        numerator_sub += value;
        numerator += numerator_sub;
        index -= 1;
    }
    let mut index = 15usize;
    while index <= 29 {
        let value = *input_ptr.add(index);
        numerator_add += value;
        numerator += numerator_add;
        index += 1;
    }
    *output_ptr.add(29) = numerator * factor;

    let mut trailing_ptr = input_ptr.add(1);
    let mut middle_ptr = input_ptr.add(15);
    let mut today_ptr = input_ptr.add(30);
    let mut write_ptr = output_ptr.add(30);
    let mut temp = *input_ptr;
    let mut remaining = input.len() - 30;
    let zero = _mm256_setzero_pd();

    while remaining >= 4 {
        let trailing = _mm256_loadu_pd(trailing_ptr.sub(1));
        let middle = _mm256_loadu_pd(middle_ptr);
        let today = _mm256_loadu_pd(today_ptr);

        let left_delta = _mm256_sub_pd(middle, trailing);
        let right_delta = _mm256_sub_pd(today, middle);
        let left_prefix = prefix4(left_delta);
        let right_prefix = prefix4(right_delta);
        let left_previous = _mm256_add_pd(
            _mm256_set1_pd(numerator_sub),
            _mm256_blend_pd(_mm256_permute4x64_pd(left_prefix, 0x90), zero, 0b0001),
        );
        let right_current = _mm256_add_pd(_mm256_set1_pd(numerator_add), right_prefix);
        let numerator_delta = _mm256_sub_pd(right_current, left_previous);
        let numerator_values = _mm256_add_pd(_mm256_set1_pd(numerator), prefix4(numerator_delta));
        _mm256_storeu_pd(
            write_ptr,
            _mm256_mul_pd(numerator_values, _mm256_set1_pd(factor)),
        );

        numerator_sub = last4(_mm256_add_pd(_mm256_set1_pd(numerator_sub), left_prefix));
        numerator_add = last4(right_current);
        numerator = last4(numerator_values);
        temp = *trailing_ptr.add(3);
        trailing_ptr = trailing_ptr.add(4);
        middle_ptr = middle_ptr.add(4);
        today_ptr = today_ptr.add(4);
        write_ptr = write_ptr.add(4);
        remaining -= 4;
    }

    while remaining != 0 {
        numerator -= numerator_sub;
        numerator_sub -= temp;
        temp = *middle_ptr;
        middle_ptr = middle_ptr.add(1);
        numerator_sub += temp;
        numerator_add -= temp;
        numerator += numerator_add;
        temp = *today_ptr;
        today_ptr = today_ptr.add(1);
        numerator_add += temp;
        numerator += temp;
        temp = *trailing_ptr;
        trailing_ptr = trailing_ptr.add(1);
        *write_ptr = numerator * factor;
        write_ptr = write_ptr.add(1);
        remaining -= 1;
    }

    Ok(())
}

/// Moving Average with Variable Period (MAVP)
///
/// Computes a simple moving average where the period can vary for each data point.
///
/// # Arguments
/// * `input` - Input data series
/// * `periods` - Array of periods (one per data point, must match input length)
/// * `min_period` - Minimum allowed period (clamped)
/// * `max_period` - Maximum allowed period (clamped)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let periods = vec![3.0; 10];
/// let result = moving_avg::mavp(&data, &periods, 2, 5).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn mavp(
    input: &[f64],
    periods: &[f64],
    min_period: usize,
    max_period: usize,
) -> Result<Array1<f64>> {
    if input.len() != periods.len() {
        return Err(TaError::InvalidParameter {
            name: "periods".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    if min_period == 0 || max_period == 0 || min_period > max_period {
        return Err(TaError::InvalidParameter {
            name: "min_period/max_period".to_string(),
            constraint: "0 < min_period <= max_period".to_string(),
        });
    }
    validate_input(input.len(), min_period)?;

    let len = input.len();
    let mut output = init_output(len);
    // A prefix sum makes variable-period windows genuinely O(1) per point.
    // The previous implementation invoked a SIMD reduction for every row,
    // which is still O(n * period) and is particularly costly for MAVP's
    // default 30-bar cap.
    let mut prefix = vec![0.0; len + 1];
    for (i, &value) in input.iter().enumerate() {
        prefix[i + 1] = prefix[i] + value;
    }
    let lookback = min_period.saturating_sub(1);
    for i in lookback..len {
        let p = (periods[i].round() as usize).clamp(min_period, max_period);
        if i + 1 >= p {
            let start = i + 1 - p;
            output[i] = (prefix[i + 1] - prefix[start]) / p as f64;
        }
    }

    Ok(output)
}

/// Hull Moving Average (HMA)
///
/// Reduces lag by applying WMA to a difference of two WMAs, then smoothing with
/// another WMA using `sqrt(period)` as the window.
///
/// Algorithm: WMA(2 * WMA(input, period/2) - WMA(input, period), sqrt(period))
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::hma(&data, 4).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
struct HmaInputWmaState {
    period: usize,
    sum: f64,
    weighted_sum: f64,
    inv_weight_sum: f64,
    reseed_countdown: usize,
}

impl HmaInputWmaState {
    fn new(period: usize) -> Self {
        Self {
            period,
            sum: 0.0,
            weighted_sum: 0.0,
            inv_weight_sum: 1.0 / (period * (period + 1) / 2) as f64,
            reseed_countdown: 8 * period,
        }
    }

    #[inline(always)]
    fn seed(&mut self, input: &[f64]) {
        for (weight, &value) in input[..self.period - 1].iter().enumerate() {
            self.sum += value;
            self.weighted_sum += value * (weight + 1) as f64;
        }
    }

    #[inline(always)]
    fn finish_first(&mut self, input: &[f64], index: usize) -> f64 {
        let value = input[index];
        self.sum += value;
        self.weighted_sum += self.period as f64 * value;
        self.reseed_countdown -= 1;
        if self.reseed_countdown == 0 {
            self.reseed(input, index);
        }
        let result = self.weighted_sum * self.inv_weight_sum;
        self.weighted_sum -= self.sum;
        result
    }

    #[inline(always)]
    fn advance(&mut self, input: &[f64], index: usize) -> f64 {
        let value = input[index];
        self.sum += value;
        self.sum -= input[index - self.period];
        self.weighted_sum += self.period as f64 * value;
        self.reseed_countdown -= 1;
        if self.reseed_countdown == 0 {
            self.reseed(input, index);
        }
        let result = self.weighted_sum * self.inv_weight_sum;
        self.weighted_sum -= self.sum;
        result
    }

    #[inline(always)]
    fn reseed(&mut self, input: &[f64], index: usize) {
        self.reseed_countdown = 8 * self.period;
        self.sum = 0.0;
        self.weighted_sum = 0.0;
        let start = index + 1 - self.period;
        for (weight, &window_value) in input[start..=index].iter().enumerate() {
            self.sum += window_value;
            self.weighted_sum += window_value * (weight + 1) as f64;
        }
    }
}

#[inline]
pub fn hma(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if period == 1 {
        validate_input(input.len(), 1)?;
        return Ok(Array1::from_vec(input.to_vec()));
    }
    validate_input(input.len(), period)?;

    // HMA is a composition of three linear-time weighted windows. Keep only
    // each window's rolling state instead of materializing two full-length
    // intermediate arrays. Preserve the established path for non-finite input
    // and for overflow/NaN intermediates, whose recovery semantics are more
    // involved than the finite fast path.
    let safe_limit = f64::MAX / (4.0 * period as f64 * period as f64);
    if input.len() < 8_192 {
        return match hma_fused_finite(input, period, Some(safe_limit)) {
            Some(output) => Ok(output),
            None => hma_materialized(input, period),
        };
    }

    // Validate finiteness and the overflow bound while the fused recurrence
    // consumes each input bar. If an exceptional value is found, discard the
    // partial output and use the established materialized compatibility path.
    match hma_fused_finite(input, period, Some(safe_limit)) {
        Some(output) => Ok(output),
        None => hma_materialized(input, period),
    }
}

fn hma_fused_finite(input: &[f64], period: usize, safe_limit: Option<f64>) -> Option<Array1<f64>> {
    let half_period = period / 2;
    let sqrt_period = (period as f64).sqrt() as usize;
    let len = input.len();
    let first_hma = period - 1 + sqrt_period - 1;
    if let Some(limit) = safe_limit {
        if input[..period]
            .iter()
            .any(|value| !value.is_finite() || value.abs() > limit)
        {
            return None;
        }
    }
    if first_hma >= len {
        return Some(Array1::from_vec(vec![f64::NAN; len]));
    }

    let mut half_wma = HmaInputWmaState::new(half_period);
    let mut full_wma = HmaInputWmaState::new(period);
    half_wma.seed(input);
    full_wma.seed(input);
    let first_half_index = half_period - 1;
    let _ = half_wma.finish_first(input, first_half_index);
    for index in first_half_index + 1..period - 1 {
        let _ = half_wma.advance(input, index);
    }

    let mut final_values = vec![0.0; sqrt_period];
    let inv_final_weight_sum = 1.0 / (sqrt_period * (sqrt_period + 1) / 2) as f64;
    let mut final_count = 1;
    let mut final_oldest = 0;
    let mut final_sum;
    let mut final_weighted_sum;
    let first_index = period - 1;
    let mut half_value = half_wma.advance(input, first_index);
    let full_value = full_wma.finish_first(input, first_index);
    let first_difference = 2.0 * half_value - full_value;
    final_values[0] = first_difference;
    final_sum = first_difference;
    final_weighted_sum = first_difference;

    let mut output = Vec::<std::mem::MaybeUninit<f64>>::with_capacity(len);
    // SAFETY: the prefix and every remaining output slot are written before
    // the vector is converted back into initialized `f64` values.
    unsafe { output.set_len(len) };
    for value in &mut output[..first_index] {
        value.write(f64::NAN);
    }
    let output_ptr = output.as_mut_ptr();
    if sqrt_period == 1 {
        unsafe {
            output_ptr
                .add(first_index)
                .write(std::mem::MaybeUninit::new(
                    final_weighted_sum * inv_final_weight_sum,
                ))
        };
    } else {
        unsafe {
            output_ptr
                .add(first_index)
                .write(std::mem::MaybeUninit::new(f64::NAN))
        };
    }

    for index in first_index + 1..=first_hma {
        if safe_limit.is_some_and(|limit| !input[index].is_finite() || input[index].abs() > limit) {
            return None;
        }
        half_value = half_wma.advance(input, index);
        let full_value = full_wma.advance(input, index);
        let difference = 2.0 * half_value - full_value;
        final_values[final_count] = difference;
        final_sum += difference;
        final_weighted_sum += difference * (final_count + 1) as f64;
        final_count += 1;
        let value = if index == first_hma {
            final_weighted_sum * inv_final_weight_sum
        } else {
            f64::NAN
        };
        unsafe {
            output_ptr
                .add(index)
                .write(std::mem::MaybeUninit::new(value))
        };
    }

    for index in first_hma + 1..len {
        if safe_limit.is_some_and(|limit| !input[index].is_finite() || input[index].abs() > limit) {
            return None;
        }
        half_value = half_wma.advance(input, index);
        let full_value = full_wma.advance(input, index);
        let difference = 2.0 * half_value - full_value;
        let old = final_values[final_oldest];
        final_weighted_sum += sqrt_period as f64 * difference - final_sum;
        final_sum += difference - old;
        final_values[final_oldest] = difference;
        final_oldest += 1;
        if final_oldest == sqrt_period {
            final_oldest = 0;
        }
        let result = final_weighted_sum * inv_final_weight_sum;
        unsafe {
            output_ptr
                .add(index)
                .write(std::mem::MaybeUninit::new(result))
        };
    }
    let mut output = std::mem::ManuallyDrop::new(output);
    let pointer = output.as_mut_ptr().cast::<f64>();
    let len = output.len();
    let capacity = output.capacity();
    // SAFETY: this function initialized the warm-up prefix and every output
    // index from `first_index` onward before converting the allocation.
    Some(Array1::from_vec(unsafe {
        Vec::from_raw_parts(pointer, len, capacity)
    }))
}

fn hma_materialized(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let half_period = period / 2;
    let sqrt_period = (period as f64).sqrt() as usize;
    let len = input.len();
    let diff_start = period - 1;
    let first_hma = diff_start + sqrt_period - 1;

    let mut output = init_output(len);
    if first_hma >= len {
        return Ok(output);
    }

    // WMA pass 1 & 2: use wma_into for half-period and full-period
    let mut wma_half = vec![f64::NAN; len];
    let mut wma_full = vec![f64::NAN; len];
    wma_into(input, half_period, &mut wma_half)?;
    wma_into(input, period, &mut wma_full)?;

    // WMA pass 3: WMA of diff = 2*wma_half - wma_full, over sqrt_period window
    let inv_ws_o = 1.0 / (sqrt_period * (sqrt_period + 1) / 2) as f64;
    let p_o = sqrt_period as f64;

    let mut o_ws = 0.0;
    let mut o_wsum = 0.0;
    for j in 0..sqrt_period {
        let idx = diff_start + j;
        let d = 2.0 * wma_half[idx] - wma_full[idx];
        o_ws += d;
        o_wsum += (j + 1) as f64 * d;
    }
    output[first_hma] = o_wsum * inv_ws_o;
    let mut o_dirty = o_ws.is_nan();

    for i in diff_start + sqrt_period..len {
        let old = 2.0 * wma_half[i - sqrt_period] - wma_full[i - sqrt_period];
        let new = 2.0 * wma_half[i] - wma_full[i];
        if o_dirty || old.is_nan() || new.is_nan() {
            let start = i + 1 - sqrt_period;
            o_ws = 0.0;
            o_wsum = 0.0;
            for (j, idx) in (start..=i).enumerate() {
                let d = 2.0 * wma_half[idx] - wma_full[idx];
                o_ws += d;
                o_wsum += (j + 1) as f64 * d;
            }
            o_dirty = o_ws.is_nan();
        } else {
            o_wsum += p_o * new - o_ws;
            o_ws += new - old;
        }
        output[i] = o_wsum * inv_ws_o;
    }

    Ok(output)
}

/// Arnaud Legoux Moving Average (ALMA)
///
/// Uses a Gaussian kernel to weight prices within the lookback window.
///
/// # Arguments
/// * `sigma` - Controls the width of the Gaussian (must be > 0)
/// * `offset` - Shifts the Gaussian peak (typically 0.0 to 1.0)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::alma(&data, 3, 6.0, 0.85).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn alma(input: &[f64], period: usize, sigma: f64, offset: f64) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if sigma <= 0.0 {
        return Err(TaError::InvalidParameter {
            name: "sigma".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    let m = offset * (period - 1) as f64;
    let s = period as f64 / sigma;

    let mut weights = vec![0.0; period];
    let mut weight_sum = 0.0;
    for (i, w) in weights.iter_mut().enumerate().take(period) {
        *w = (-((i as f64 - m).powi(2)) / (2.0 * s * s)).exp();
        weight_sum += *w;
    }

    let len = input.len();
    let mut output = init_output(len);

    let inv_weight_sum = 1.0 / weight_sum;
    let has_nan = input.iter().any(|v| v.is_nan());

    if has_nan {
        for i in period - 1..len {
            let start = i + 1 - period;
            let mut sum = 0.0;
            let mut found_nan = false;
            for j in 0..period {
                let val = unsafe { *input.get_unchecked(start + j) };
                if val.is_nan() {
                    found_nan = true;
                    break;
                }
                sum += val * unsafe { *weights.get_unchecked(j) };
            }
            if !found_nan {
                output[i] = sum * inv_weight_sum;
            }
        }
    } else {
        for i in period - 1..len {
            let start = i + 1 - period;
            let mut sum = 0.0;
            for j in 0..period {
                sum += unsafe { *input.get_unchecked(start + j) }
                    * unsafe { *weights.get_unchecked(j) };
            }
            output[i] = sum * inv_weight_sum;
        }
    }

    Ok(output)
}

/// McGinley Dynamic
///
/// A self-adjusting moving average that tracks price with minimal lag.
///
/// MD = MD_prev + (Close - MD_prev) / (period * (Close / MD_prev)^4)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![10.0, 11.0, 12.0, 11.5, 13.0, 14.0, 13.5, 15.0, 16.0, 17.0];
/// let result = moving_avg::mcginley(&data, 14).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn mcginley(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), 1)?;

    let len = input.len();
    let mut output = init_output(len);
    let period_f = period as f64;

    if input[0].is_nan() {
        return Ok(output);
    }
    output[0] = input[0];

    let inv_period = 1.0 / period_f;
    let mut prev = output[0];
    for i in 1..len {
        let close = input[i];
        if close.is_nan() {
            prev = f64::NAN;
            continue;
        }
        if prev.is_nan() {
            continue;
        }
        if prev.abs() < crate::utils::NUMERIC_EPSILON {
            output[i] = close;
            prev = close;
            continue;
        }
        let ratio = close / prev;
        let r2 = ratio * ratio;
        let r4 = r2 * r2;
        let adj = (close - prev) * inv_period / r4;
        prev += adj;
        output[i] = prev;
    }

    Ok(output)
}

/// Zero Lag Exponential Moving Average (ZLEMA)
///
/// Eliminates lag by applying EMA to a de-lagged price series.
///
/// lag = (period - 1) / 2, EMA(2 * close - close\[lag\], period)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::zlema(&data, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn zlema(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    let mut output = crate::utils::uninit_output(input.len());
    zlema_compute(input, period, &mut output, false);
    Ok(Array1::from_vec(output))
}

/// Zero-Lag Exponential Moving Average written into a caller-owned output.
///
/// The recurrence and seed order match [`zlema`]. Writing into the supplied
/// slice lets compiled formula plans avoid an intermediate `Array1` allocation.
pub fn zlema_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    zlema_compute(input, period, output, true);
    Ok(())
}

#[inline]
fn zlema_compute(input: &[f64], period: usize, output: &mut [f64], initialize_all: bool) {
    let lag = (period - 1) / 2;
    let len = input.len();
    let k = smoothing_factor(period);
    let inv_period = 1.0 / period as f64;
    let ema_start = lag + period - 1;
    if initialize_all {
        output.fill(f64::NAN);
    } else {
        output[..ema_start.min(len)].fill(f64::NAN);
    }
    if ema_start >= len {
        return;
    }

    let adj = |i: usize| -> f64 { 2.0 * input[i] - input[i - lag] };
    let mut sum = 0.0;
    for i in lag..lag + period {
        sum += adj(i);
    }
    let mut prev = sum * inv_period;
    output[ema_start] = prev;

    let steady_start = ema_start + 1;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if len - steady_start >= 256 && std::is_x86_feature_detected!("fma") {
        // SAFETY: runtime detection establishes FMA support and the seed is
        // already written; the helper writes every remaining output slot.
        unsafe { zlema_steady_fma(input, output, steady_start, lag, k, prev) };
        return;
    }
    for i in steady_start..len {
        let a = adj(i);
        prev = (a - prev) * k + prev;
        output[i] = prev;
    }
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn zlema_steady_fma(
    input: &[f64],
    output: &mut [f64],
    start: usize,
    lag: usize,
    k: f64,
    mut previous: f64,
) {
    for index in start..input.len() {
        let adjusted = 2.0 * input[index] - input[index - lag];
        previous = (adjusted - previous).mul_add(k, previous);
        output[index] = previous;
    }
}

/// Variable Index Dynamic Average (VIDYA)
///
/// An adaptive EMA whose smoothing constant varies with the Chande Momentum Oscillator.
///
/// SC = 2 / (period + 1), VIDYA = SC * |CMO| * Close + (1 - SC * |CMO|) * VIDYA_prev
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = moving_avg::vidya(&data, 5, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn vidya(input: &[f64], period: usize, cmo_period: usize) -> Result<Array1<f64>> {
    if period == 0 || cmo_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period/cmo_period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period.max(cmo_period + 1))?;

    let len = input.len();
    let mut output = init_output(len);
    let sc = smoothing_factor(period);

    let start = cmo_period.max(period - 1);
    if start >= len {
        return Ok(output);
    }

    if input[start].is_nan() {
        return Ok(output);
    }
    output[start] = input[start];

    let mut sum_up = 0.0;
    let mut sum_down = 0.0;
    for j in start - cmo_period + 1..=start {
        let change = input[j] - input[j - 1];
        if change > 0.0 {
            sum_up += change;
        } else {
            sum_down -= change;
        }
    }

    for i in start + 1..len {
        let close = input[i];
        if close.is_nan() || output[i - 1].is_nan() {
            continue;
        }

        let entering_change = input[i] - input[i - 1];
        if entering_change > 0.0 {
            sum_up += entering_change;
        } else {
            sum_down -= entering_change;
        }

        let leaving_idx = i - cmo_period;
        let leaving_change = input[leaving_idx + 1] - input[leaving_idx];
        if leaving_change > 0.0 {
            sum_up -= leaving_change;
        } else {
            sum_down += leaving_change;
        }

        let denom = sum_up + sum_down;
        let cmo_factor = if denom.abs() > crate::utils::NUMERIC_EPSILON {
            ((sum_up - sum_down) / denom).abs()
        } else {
            0.0
        };

        let alpha = sc * cmo_factor;
        output[i] = alpha * close + (1.0 - alpha) * output[i - 1];
    }

    Ok(output)
}

const VWMA_SINGLE_PASS_MIN_ROWS: usize = 500_000;

/// Rolling VWMA path for very large inputs. It folds NaN tracking into the
/// rolling pass so clean inputs do not need a separate full-length scan.
#[inline]
fn vwma_single_pass_into(input: &[f64], volume: &[f64], period: usize, output: &mut [f64]) {
    output[..period - 1].fill(f64::NAN);
    let mut price_volume = 0.0;
    let mut total_volume = 0.0;
    let mut dirty = false;
    for index in 0..period {
        if input[index].is_nan() || volume[index].is_nan() {
            dirty = true;
        }
        price_volume += input[index] * volume[index];
        total_volume += volume[index];
    }
    output[period - 1] = if !dirty && total_volume.abs() > crate::utils::NUMERIC_EPSILON {
        price_volume / total_volume
    } else {
        f64::NAN
    };

    for index in period..input.len() {
        let old_index = index - period;
        if dirty
            || input[old_index].is_nan()
            || volume[old_index].is_nan()
            || input[index].is_nan()
            || volume[index].is_nan()
        {
            let start = index + 1 - period;
            price_volume = 0.0;
            total_volume = 0.0;
            dirty = false;
            for cursor in start..=index {
                if input[cursor].is_nan() || volume[cursor].is_nan() {
                    dirty = true;
                    break;
                }
                price_volume += input[cursor] * volume[cursor];
                total_volume += volume[cursor];
            }
        } else {
            price_volume += input[index] * volume[index] - input[old_index] * volume[old_index];
            total_volume += volume[index] - volume[old_index];
        }
        output[index] = if !dirty && total_volume.abs() > crate::utils::NUMERIC_EPSILON {
            price_volume / total_volume
        } else {
            f64::NAN
        };
    }
}

/// VWMA = SUM(Close * Volume, period) / SUM(Volume, period)
///
/// # Examples
///
/// ```
/// use finkit::math::moving_avg;
///
/// let data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0];
/// let volume = vec![1.0; 10];
/// let result = moving_avg::vwma(&data, &volume, 3).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
#[inline]
pub fn vwma(input: &[f64], volume: &[f64], period: usize) -> Result<Array1<f64>> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if input.len() != volume.len() {
        return Err(TaError::InvalidParameter {
            name: "volume".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    let len = input.len();
    let mut output = crate::utils::uninit_output(len);
    if len >= VWMA_SINGLE_PASS_MIN_ROWS {
        vwma_single_pass_into(input, volume, period, &mut output);
        return Ok(Array1::from_vec(output));
    }
    output[..period - 1].fill(f64::NAN);
    let clean = input
        .iter()
        .zip(volume)
        .all(|(&price, &weight)| !price.is_nan() && !weight.is_nan());

    if clean {
        let mut pv_sum = 0.0f64;
        let mut vol_sum = 0.0f64;
        for j in 0..period {
            pv_sum += input[j] * volume[j];
            vol_sum += volume[j];
        }
        output[period - 1] = if vol_sum.abs() > crate::utils::NUMERIC_EPSILON {
            pv_sum / vol_sum
        } else {
            f64::NAN
        };
        for i in period..len {
            pv_sum += input[i] * volume[i] - input[i - period] * volume[i - period];
            vol_sum += volume[i] - volume[i - period];
            output[i] = if vol_sum.abs() > crate::utils::NUMERIC_EPSILON {
                pv_sum / vol_sum
            } else {
                f64::NAN
            };
        }
    } else {
        let mut pv_sum = 0.0f64;
        let mut vol_sum = 0.0f64;
        let mut dirty = false;

        for j in 0..period {
            if input[j].is_nan() || volume[j].is_nan() {
                dirty = true;
            }
            pv_sum += input[j] * volume[j];
            vol_sum += volume[j];
        }
        output[period - 1] = if !dirty && vol_sum.abs() > crate::utils::NUMERIC_EPSILON {
            pv_sum / vol_sum
        } else {
            f64::NAN
        };

        for i in period..len {
            let old_v = input[i - period];
            let old_vol = volume[i - period];
            let new_v = input[i];
            let new_vol = volume[i];

            if dirty || old_v.is_nan() || old_vol.is_nan() || new_v.is_nan() || new_vol.is_nan() {
                let start = i + 1 - period;
                pv_sum = 0.0;
                vol_sum = 0.0;
                dirty = false;
                for j in start..=i {
                    if input[j].is_nan() || volume[j].is_nan() {
                        dirty = true;
                        break;
                    }
                    pv_sum += input[j] * volume[j];
                    vol_sum += volume[j];
                }
            } else {
                pv_sum += new_v * new_vol - old_v * old_vol;
                vol_sum += new_vol - old_vol;
            }
            output[i] = if !dirty && vol_sum.abs() > crate::utils::NUMERIC_EPSILON {
                pv_sum / vol_sum
            } else {
                f64::NAN
            };
        }
    }

    Ok(Array1::from_vec(output))
}

/// Compute VWMA directly into a caller-owned output slice.
///
/// This is the allocation-free formula/FFI counterpart of [`vwma`].  The
/// clean-input path is a single rolling numerator/denominator recurrence;
/// windows containing NaN values are rebuilt only when the dirty window
/// changes, preserving the public function's warm-up and missing-data rules.
#[inline]
pub fn vwma_into(input: &[f64], volume: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if input.len() != volume.len() || input.len() != output.len() {
        return Err(TaError::InvalidParameter {
            name: "input, volume, output".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    if input.len() >= VWMA_SINGLE_PASS_MIN_ROWS {
        vwma_single_pass_into(input, volume, period, output);
        return Ok(());
    }
    output[..period - 1].fill(f64::NAN);
    let len = input.len();
    let clean = input
        .iter()
        .zip(volume)
        .all(|(&price, &weight)| !price.is_nan() && !weight.is_nan());

    if clean {
        let mut price_volume = 0.0;
        let mut total_volume = 0.0;
        for index in 0..period {
            price_volume += input[index] * volume[index];
            total_volume += volume[index];
        }
        output[period - 1] = if total_volume.abs() > crate::utils::NUMERIC_EPSILON {
            price_volume / total_volume
        } else {
            f64::NAN
        };
        for index in period..len {
            price_volume +=
                input[index] * volume[index] - input[index - period] * volume[index - period];
            total_volume += volume[index] - volume[index - period];
            output[index] = if total_volume.abs() > crate::utils::NUMERIC_EPSILON {
                price_volume / total_volume
            } else {
                f64::NAN
            };
        }
        return Ok(());
    }

    for index in period - 1..len {
        let start = index + 1 - period;
        let mut price_volume = 0.0;
        let mut total_volume = 0.0;
        let mut valid = true;
        for j in start..=index {
            if input[j].is_nan() || volume[j].is_nan() {
                valid = false;
                break;
            }
            price_volume += input[j] * volume[j];
            total_volume += volume[j];
        }
        output[index] = if valid && total_volume.abs() > crate::utils::NUMERIC_EPSILON {
            price_volume / total_volume
        } else {
            f64::NAN
        };
    }
    Ok(())
}

/// Compute Exponential Moving Averages for **multiple periods in a single pass**.
///
/// This is the workhorse helper for downstream strategies that need the same
/// EMA value at many lookbacks (5/10/20/30/60/120 day, common in Chinese
/// multi-period resonance systems). Each output slice is filled in place.
///
/// # Algorithm
/// 1. For every period, seed the EMA with the SMA of the first `period` bars
///    (same convention as the single-period `ema`).
/// 2. From the first valid bar onward, advance every EMA independently.
///    Because the EMA recurrence is O(1) per bar, the total work is
///    `O(len * num_periods)` with no per-call allocation — strictly better
///    than calling `ema` `num_periods` times, which re-scans the input
///    `num_periods` times and allocates `num_periods` `Vec`s`.
///
/// # Arguments
/// * `input`     — input data series
/// * `periods`   — slice of distinct periods; each must be `>= 1` and `<= input.len()`
/// * `outputs`   — slice of pre-allocated output buffers; must match `periods`
///   in length and each buffer must have length `== input.len()`
///
/// # Errors
/// Returns `TaError::InvalidParameter` if any period is out of range,
/// the input is empty / non-finite, or the output buffers have the wrong shape.
///
/// # Example
/// ```rust
/// use finkit::math::moving_avg::ema_multi_periods;
/// let data: Vec<f64> = (1..=20).map(|i| i as f64).collect();
/// let mut buf5  = vec![0.0; data.len()];
/// let mut buf10 = vec![0.0; data.len()];
/// ema_multi_periods(&data, &[5, 10], &mut [&mut buf5, &mut buf10]).unwrap();
/// assert!(buf5[4]  > 0.0);
/// assert!(buf10[9] > 0.0);
/// ```
pub fn ema_multi_periods(
    input: &[f64],
    periods: &[usize],
    outputs: &mut [&mut [f64]],
) -> Result<()> {
    if periods.len() != outputs.len() {
        return Err(TaError::InvalidParameter {
            name: "outputs".to_string(),
            constraint: format!(
                "expected {} output buffers (one per period), got {}",
                periods.len(),
                outputs.len()
            ),
        });
    }
    if periods.is_empty() {
        return Ok(());
    }
    reject_if_non_finite("ema_multi_periods", input)?;
    let len = input.len();
    if len == 0 {
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: "non-empty".to_string(),
        });
    }
    for &p in periods {
        if p == 0 {
            return Err(TaError::InvalidParameter {
                name: "period".to_string(),
                constraint: "greater than 0".to_string(),
            });
        }
        if p > len {
            return Err(TaError::InvalidParameter {
                name: "period".to_string(),
                constraint: format!("at most input length ({len})"),
            });
        }
    }
    for out in outputs.iter() {
        if out.len() != len {
            return Err(TaError::InvalidParameter {
                name: "output".to_string(),
                constraint: "must have the same length as input".to_string(),
            });
        }
    }

    let n = periods.len();
    let mut alphas: Vec<f64> = Vec::with_capacity(n);
    let mut seeds: Vec<f64> = Vec::with_capacity(n);
    for &p in periods {
        alphas.push(smoothing_factor(p));
        let seed = if p == 1 {
            input[0]
        } else {
            simd_horizontal_sum(&input[..p]) / p as f64
        };
        seeds.push(seed);
    }

    let mut prev: Vec<f64> = seeds.clone();
    let start_idx: Vec<usize> = periods.iter().map(|&p| p - 1).collect();

    for (j, out) in outputs.iter_mut().enumerate() {
        let s = start_idx[j];
        if s > 0 {
            crate::utils::simd_fill_nan(&mut out[..s]);
        }
        out[s] = seeds[j];
    }

    for i in 0..len {
        let x = input[i];
        for j in 0..n {
            if i < start_idx[j] {
                continue;
            }
            if i == start_idx[j] {
                continue;
            }
            let a = alphas[j];
            prev[j] = (x - prev[j]) * a + prev[j];
            outputs[j][i] = prev[j];
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    fn assert_slices_match(a: &Array1<f64>, b: &[f64]) {
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            if x.is_nan() {
                assert!(y.is_nan());
            } else {
                assert_relative_eq!(*x, *y, epsilon = 1e-15);
            }
        }
    }

    #[test]
    fn rma_seed_and_steady_state_paths_preserve_nan_contract() {
        let input = [f64::NAN, 2.0, 4.0, f64::NAN, 6.0, 8.0];
        let result = rma(&input, 2).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_eq!(result[2], 3.0);
        assert!(result[3].is_nan());
        assert_eq!(result[4], 4.5);
        assert_eq!(result[5], 6.25);

        let insufficient = rma(&[1.0, f64::NAN, 2.0], 3).unwrap();
        assert!(insufficient.iter().all(|value| value.is_nan()));
    }

    #[test]
    fn test_sma() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = sma(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 2.0, epsilon = 1e-10);
        assert_relative_eq!(result[3], 3.0, epsilon = 1e-10);
        assert_relative_eq!(result[4], 4.0, epsilon = 1e-10);
    }

    /// A leading run of *any* non-finite value is warm-up (`leading_warmup`
    /// tests `is_finite`, not `is_nan`), so a leading `inf` must not be
    /// rejected — only a non-finite bar *after* the series has started is.
    #[test]
    fn test_sma_leading_inf_is_warmup_not_error() {
        let input = vec![f64::INFINITY, f64::INFINITY, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let result = sma(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(result[3].is_nan());
        assert_relative_eq!(result[4], 2.0, epsilon = 1e-10);
        assert_relative_eq!(result[5], 3.0, epsilon = 1e-10);
        assert_relative_eq!(result[6], 4.0, epsilon = 1e-10);
        assert_relative_eq!(result[7], 5.0, epsilon = 1e-10);
    }

    #[test]
    fn test_sma_rejects_non_finite_after_start() {
        let input = vec![f64::NAN, 1.0, 2.0, f64::INFINITY, 4.0];
        assert!(sma(&input, 3).is_err());
        let nan_mid = vec![1.0, 2.0, f64::NAN, 4.0, 5.0];
        assert!(sma(&nan_mid, 3).is_err());
    }

    #[test]
    fn test_sma_into_matches_sma() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let expected = sma(&input, 3).unwrap();
        let mut output = vec![0.0; input.len()];
        sma_into(&input, 3, &mut output).unwrap();
        assert_slices_match(&expected, &output);
    }

    #[test]
    fn test_sma20_into_matches_generic_sma() {
        let input: Vec<f64> = (0..97).map(|i| (i as f64 * 0.37).sin()).collect();
        let expected = sma(&input, 20).unwrap();
        let mut output = vec![0.0; input.len()];
        sma20_into(&input, &mut output).unwrap();
        assert_slices_match(&expected, &output);
    }

    #[test]
    fn test_sma_into_invalid_output_len() {
        let input = vec![1.0, 2.0, 3.0];
        let mut output = vec![0.0; 2];
        assert!(sma_into(&input, 2, &mut output).is_err());
    }

    #[test]
    fn test_ema() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = ema(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 2.0, epsilon = 1e-10);
        assert!(result[3] > 2.0 && result[3] < 4.0);
    }

    #[test]
    fn test_ema_into_matches_ema() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let expected = ema(&input, 3).unwrap();
        let mut output = vec![0.0; input.len()];
        ema_into(&input, 3, &mut output).unwrap();
        assert_slices_match(&expected, &output);
    }

    #[test]
    fn test_ema_first_value_seed() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = ema_with_seed(&input, 3, EmaSeed::FirstValue).unwrap();
        assert_eq!(result[0], 1.0);
        let k = 2.0 / 4.0;
        let expected1 = 2.0 * k + 1.0 * (1.0 - k);
        assert_relative_eq!(result[1], expected1, epsilon = 1e-10);
        let expected2 = 3.0 * k + expected1 * (1.0 - k);
        assert_relative_eq!(result[2], expected2, epsilon = 1e-10);
        assert!(result.iter().all(|v| !v.is_nan()));
    }

    #[test]
    fn test_ema_default_is_sma_seed() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let default = ema(&input, 3).unwrap();
        let explicit = ema_with_seed(&input, 3, EmaSeed::Sma).unwrap();
        assert_slices_match(&default, explicit.as_slice().unwrap());
        assert!(default[0].is_nan() && default[1].is_nan());
    }

    #[test]
    fn test_wma() {
        let input = vec![1.0, 2.0, 3.0];
        let result = wma(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        let expected = (1.0 * 1.0 + 2.0 * 2.0 + 3.0 * 3.0) / 6.0;
        assert_relative_eq!(result[2], expected, epsilon = 1e-10);
    }

    #[test]
    fn test_wma_into_matches_wma() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let expected = wma(&input, 3).unwrap();
        let mut output = vec![0.0; input.len()];
        wma_into(&input, 3, &mut output).unwrap();
        assert_slices_match(&expected, &output);
    }

    #[test]
    fn test_wma_into_invalid_output_len() {
        let input = vec![1.0, 2.0, 3.0];
        let mut output = vec![0.0; 2];
        assert!(wma_into(&input, 2, &mut output).is_err());
    }

    #[test]
    fn test_wma_simd_matches_wma() {
        for &n in &[1usize, 5, 16, 20, 64, 100, 257, 1000] {
            for &period in &[1usize, 2, 3, 5, 7, 20, 50] {
                if period > n {
                    continue;
                }
                let input: Vec<f64> = (0..n).map(|i| (i as f64) * 0.5 + 1.0).collect();
                let expected = wma(&input, period).unwrap();
                let simd = wma_simd(&input, period).unwrap();
                for i in 0..n {
                    if expected[i].is_nan() {
                        assert!(simd[i].is_nan(), "n={n} period={period} i={i}");
                    } else {
                        let diff = (expected[i] - simd[i]).abs();
                        let tol = 1e-9 * expected[i].abs().max(1.0);
                        assert!(
                            diff < tol,
                            "mismatch n={n} period={period} i={i}: expected={} simd={} diff={diff}",
                            expected[i],
                            simd[i]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_wma_into_simd_matches_wma_into() {
        let input: Vec<f64> = (0..256).map(|i| ((i as f64) * 0.13).sin() * 10.0).collect();
        for &period in &[1usize, 3, 5, 10, 20, 30] {
            let mut a = vec![0.0; input.len()];
            let mut b = vec![0.0; input.len()];
            wma_into(&input, period, &mut a).unwrap();
            wma_into_simd(&input, period, &mut b).unwrap();
            for i in 0..input.len() {
                if a[i].is_nan() {
                    assert!(b[i].is_nan(), "period={period} i={i}");
                } else {
                    assert!(
                        (a[i] - b[i]).abs() < 1e-9,
                        "period={period} i={i} a={} b={}",
                        a[i],
                        b[i]
                    );
                }
            }
        }
    }

    #[test]
    fn test_dema() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = dema(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(result[3].is_nan());
        assert!(!result[4].is_nan());
    }

    #[test]
    fn test_tema() {
        let input = vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
        ];
        let result = tema(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
    }

    #[test]
    fn test_kama() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = kama(&input, 5, 2, 30).unwrap();
        assert!(result[0].is_nan());
        assert!(result[3].is_nan());
        assert_relative_eq!(result[4], 5.0, epsilon = 1e-10);
    }

    #[test]
    fn test_empty_input() {
        assert!(sma(&[], 5).is_err());
        assert!(ema(&[], 5).is_err());
        assert!(wma(&[], 5).is_err());
    }

    #[test]
    fn test_invalid_period() {
        assert!(sma(&[1.0], 0).is_err());
        assert!(ema(&[1.0], 0).is_err());
    }

    #[test]
    fn test_hma() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = hma(&input, 4).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(result[3].is_nan());
        assert!(!result[4].is_nan());
        assert!(result[4] > 0.0);
    }

    #[test]
    fn test_hma_fused_matches_materialized_bit_for_bit() {
        let input = (0..4096)
            .map(|index| {
                let x = index as f64;
                (x * 0.013).sin() * 17.0 + (x * 0.0031).cos() * 4.0 + x * 0.0007
            })
            .collect::<Vec<_>>();
        for period in [2, 3, 4, 5, 9, 20, 31, 64, 257] {
            let fused = hma(&input, period).unwrap();
            let materialized = hma_materialized(&input, period).unwrap();
            assert_eq!(fused.len(), materialized.len());
            for (index, (actual, expected)) in fused.iter().zip(materialized.iter()).enumerate() {
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "period={period}, index={index}, fused={actual}, reference={expected}"
                );
            }
        }
    }

    #[test]
    fn test_hma_short_guarded_fallback_matches_materialized() {
        let source = (0..256)
            .map(|index| {
                let x = index as f64;
                (x * 0.013).sin() * 17.0 + (x * 0.0031).cos() * 4.0 + x * 0.0007
            })
            .collect::<Vec<_>>();
        for exceptional in [f64::NAN, f64::MAX * 0.5] {
            let mut input = source.clone();
            input[150] = exceptional;
            let actual = hma(&input, 20).unwrap();
            let expected = hma_materialized(&input, 20).unwrap();
            for (index, (actual, expected)) in actual.iter().zip(expected.iter()).enumerate() {
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "exceptional={exceptional}, index={index}, actual={actual}, expected={expected}"
                );
            }
        }
    }

    #[test]
    fn test_simd_max_abs_finite_rejects_non_finite_values() {
        assert_eq!(
            crate::math::simd_ops::simd_max_abs_finite(&[-4.0, 1.5, 3.0, -2.0, 0.0]),
            Some(4.0)
        );
        assert_eq!(crate::math::simd_ops::simd_max_abs_finite(&[]), Some(0.0));
        assert_eq!(
            crate::math::simd_ops::simd_max_abs_finite(&[1.0, f64::NAN]),
            None
        );
        assert_eq!(
            crate::math::simd_ops::simd_max_abs_finite(&[1.0, f64::INFINITY]),
            None
        );
    }

    #[test]
    fn test_hma_invalid_period() {
        assert!(hma(&[1.0, 2.0], 0).is_err());
        assert!(hma(&[], 4).is_err());
    }

    #[test]
    fn test_hma_period_one_is_identity() {
        let input = [1.0, f64::NAN, -3.0];
        let result = hma(&input, 1).unwrap();
        assert_eq!(result[0], input[0]);
        assert!(result[1].is_nan());
        assert_eq!(result[2], input[2]);
    }

    #[test]
    fn test_alma() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = alma(&input, 3, 6.0, 0.85).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(!result[2].is_nan());
        assert!(result[2] > 1.0 && result[2] < 5.0);
    }

    #[test]
    fn test_alma_invalid_sigma() {
        assert!(alma(&[1.0, 2.0, 3.0], 3, 0.0, 0.85).is_err());
        assert!(alma(&[1.0, 2.0, 3.0], 3, -1.0, 0.85).is_err());
    }

    #[test]
    fn test_mcginley() {
        let input = vec![10.0, 11.0, 12.0, 11.5, 13.0];
        let result = mcginley(&input, 14).unwrap();
        assert_relative_eq!(result[0], 10.0, epsilon = 1e-10);
        assert!(!result[1].is_nan());
        assert!(result[1] > 10.0 && result[1] < 11.0);
    }

    #[test]
    fn test_mcginley_nan_input() {
        let input = vec![10.0, f64::NAN, 12.0];
        let result = mcginley(&input, 5).unwrap();
        assert_relative_eq!(result[0], 10.0, epsilon = 1e-10);
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
    }

    #[test]
    fn test_zlema() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let result = zlema(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(!result[3].is_nan());
    }

    #[test]
    fn test_vidya() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = vidya(&input, 5, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(result[3].is_nan());
        assert!(!result[4].is_nan());
        assert!(result[9] > result[4]);
    }

    #[test]
    fn test_vidya_invalid_params() {
        assert!(vidya(&[1.0, 2.0], 0, 3).is_err());
        assert!(vidya(&[1.0, 2.0], 5, 0).is_err());
    }

    #[test]
    fn test_vwma() {
        let input = vec![10.0, 20.0, 30.0];
        let volume = vec![1.0, 1.0, 1.0];
        let result = vwma(&input, &volume, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 20.0, epsilon = 1e-10);
    }

    #[test]
    fn test_vwma_weighted() {
        let input = vec![10.0, 20.0, 30.0];
        let volume = vec![1.0, 1.0, 3.0];
        let result = vwma(&input, &volume, 3).unwrap();
        let expected = (10.0 * 1.0 + 20.0 * 1.0 + 30.0 * 3.0) / (1.0 + 1.0 + 3.0);
        assert_relative_eq!(result[2], expected, epsilon = 1e-10);
    }

    #[test]
    fn test_vwma_length_mismatch() {
        assert!(vwma(&[1.0, 2.0], &[1.0], 2).is_err());
    }

    #[test]
    fn test_vwma_nan_input() {
        let input = vec![10.0, f64::NAN, 30.0];
        let volume = vec![1.0, 1.0, 1.0];
        let result = vwma(&input, &volume, 2).unwrap();
        assert!(result[1].is_nan());
    }

    #[test]
    fn test_ema_multi_periods_matches_single() {
        let data: Vec<f64> = (1..=200)
            .map(|i| 100.0 + (i as f64 * 0.37).sin() * 5.0)
            .collect();
        let periods = [3usize, 5, 10, 20, 30, 60];
        let mut bufs: Vec<Vec<f64>> = periods.iter().map(|_| vec![0.0; data.len()]).collect();
        {
            let mut refs: Vec<&mut [f64]> = bufs.iter_mut().map(|b| b.as_mut_slice()).collect();
            ema_multi_periods(&data, &periods, &mut refs).unwrap();
        }
        for (j, &p) in periods.iter().enumerate() {
            let expected = ema(&data, p).unwrap();
            for i in 0..data.len() {
                if expected[i].is_nan() {
                    assert!(bufs[j][i].is_nan(), "p={p} i={i}");
                } else {
                    assert_relative_eq!(bufs[j][i], expected[i], epsilon = 1e-12);
                }
            }
        }
    }

    #[test]
    fn test_ema_multi_periods_empty_periods() {
        let data = vec![1.0, 2.0, 3.0];
        let r = ema_multi_periods(&data, &[], &mut []);
        assert!(r.is_ok());
    }

    #[test]
    fn test_ema_multi_periods_period_too_large() {
        let data = vec![1.0, 2.0, 3.0];
        let mut a = vec![0.0; data.len()];
        let r = ema_multi_periods(&data, &[5], &mut [&mut a]);
        assert!(r.is_err());
    }

    #[test]
    fn test_ema_multi_periods_output_len_mismatch() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mut a = vec![0.0; data.len()];
        let mut b = vec![0.0; 2];
        let r = ema_multi_periods(&data, &[3, 5], &mut [&mut a, &mut b]);
        assert!(r.is_err());
    }
}
