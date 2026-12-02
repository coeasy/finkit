//! MACD, MACDEXT and MACDFIX.

use super::prelude::*;

/// MACD Result
#[derive(Debug, Clone)]
pub struct MacdResult {
    /// MACD line
    pub macd: Array1<f64>,
    /// Signal line
    pub signal: Array1<f64>,
    /// Histogram
    pub hist: Array1<f64>,
}

/// Moving Average Convergence Divergence (MACD)
///
/// Shows the relationship between two moving averages of a security's price.
///
/// # Arguments
/// * `input` - Input data series
/// * `fast_period` - Fast EMA period
/// * `slow_period` - Slow EMA period
/// * `signal_period` - Signal line EMA period
///
/// # Returns
/// MacdResult containing MACD, signal, and histogram
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close: Vec<f64> = (1..=35).map(|x| x as f64).collect();
/// let result = indicators::macd(&close, 12, 26, 9).unwrap();
/// assert_eq!(result.macd.len(), 35);
/// ```
#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(fast_period, slow_period, signal_period, len = input.len())))]
#[inline]
pub fn macd(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Result<MacdResult> {
    if fast_period >= slow_period {
        return Err(TaError::InvalidParameter {
            name: "fast_period".to_string(),
            constraint: "less than slow_period".to_string(),
        });
    }
    if signal_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "signal_period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if let Some(idx) = crate::math::simd_ops::simd_first_non_finite(input) {
        #[cfg(feature = "metrics")]
        crate::metrics::input_rejected("macd", "non_finite");
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {idx}"),
        });
    }
    validate_input(input.len(), slow_period + signal_period - 1)?;

    #[cfg(feature = "metrics")]
    {
        crate::metrics::indicator_called("macd");
        let start = std::time::Instant::now();
        let result = macd_inner(input, fast_period, slow_period, signal_period);
        crate::metrics::record_indicator_duration("macd", start.elapsed().as_secs_f64());
        return result;
    }
    #[cfg(not(feature = "metrics"))]
    macd_inner(input, fast_period, slow_period, signal_period)
}

#[allow(clippy::too_many_arguments)]
#[inline]
pub(crate) fn macd_inner(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Result<MacdResult> {
    let len = input.len();
    // The fused kernel writes every output slot once. The MACD line values
    // needed to seed the signal EMA are accumulated as scalars, so we do not
    // materialize and reread a full intermediate MACD series.
    let mut macd_line = Vec::with_capacity(len);
    let mut signal = Vec::with_capacity(len);
    let mut hist = Vec::with_capacity(len);
    unsafe {
        macd_line.set_len(len);
        signal.set_len(len);
        hist.set_len(len);
    }

    macd_fused_kernel(
        input,
        fast_period,
        slow_period,
        signal_period,
        &mut macd_line,
        &mut signal,
        &mut hist,
    );

    Ok(MacdResult {
        macd: Array1::from_vec(macd_line),
        signal: Array1::from_vec(signal),
        hist: Array1::from_vec(hist),
    })
}

/// Run the TA-Lib MACD recurrence while streaming its MACD values directly
/// into the signal seed and outputs. Every output element is initialized here;
/// pre-signal MACD values stay private scalars because the public API masks them
/// as warm-up values anyway.
#[inline]
fn macd_fused_kernel(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    histogram: &mut [f64],
) {
    let len = input.len();
    let macd_start = slow_period - 1;
    let signal_start = macd_start + signal_period - 1;
    let warmup_end = signal_start.min(len);
    macd_line[..warmup_end].fill(f64::NAN);
    signal[..warmup_end].fill(f64::NAN);
    histogram[..warmup_end].fill(f64::NAN);
    if len <= signal_start {
        return;
    }

    let fast_k = 2.0 / (fast_period as f64 + 1.0);
    let slow_k = 2.0 / (slow_period as f64 + 1.0);
    let signal_k = 2.0 / (signal_period as f64 + 1.0);
    let offset = slow_period - fast_period;
    let mut slow_sum = 0.0;
    for &value in &input[..offset] {
        slow_sum += value;
    }
    let mut fast_sum = 0.0;
    for &value in &input[offset..slow_period] {
        fast_sum += value;
        slow_sum += value;
    }
    let mut previous_fast = fast_sum / fast_period as f64;
    let mut previous_slow = slow_sum / slow_period as f64;
    let mut signal_seed = 0.0;
    let mut previous_signal = 0.0;

    for i in macd_start..len {
        if i > macd_start {
            let value = input[i];
            previous_fast = (value - previous_fast) * fast_k + previous_fast;
            previous_slow = (value - previous_slow) * slow_k + previous_slow;
        }
        let macd_value = previous_fast - previous_slow;
        if i < signal_start {
            signal_seed += macd_value;
            continue;
        }

        macd_line[i] = macd_value;
        previous_signal = if i == signal_start {
            (signal_seed + macd_value) / signal_period as f64
        } else {
            (macd_value - previous_signal) * signal_k + previous_signal
        };
        signal[i] = previous_signal;
        histogram[i] = macd_value - previous_signal;
    }
}

/// MACD with controllable MA type (MACDEXT)
///
/// Like MACD but allows choosing the MA type for fast, slow, and signal lines.
///
/// # Examples
///
/// ```
/// use finkit::indicators::{self, MaType};
///
/// let close: Vec<f64> = (1..=30).map(|x| x as f64).collect();
/// let result = indicators::macdext(&close, 12, MaType::Ema, 26, MaType::Ema, 9, MaType::Ema).unwrap();
/// assert_eq!(result.macd.len(), 30);
/// ```
pub(crate) fn macdext_sma(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Result<MacdResult> {
    if fast_period == 0 || slow_period == 0 || signal_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "fast_period/slow_period/signal_period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    let lookback = slow_period + signal_period - 1;
    validate_input(input.len(), lookback)?;

    let len = input.len();
    let mut macd_line = vec![f64::NAN; len];
    let mut fast_sum = input[..fast_period].iter().sum::<f64>();
    let mut slow_sum = input[..slow_period].iter().sum::<f64>();
    let fast_start = fast_period - 1;
    let slow_start = slow_period - 1;

    for i in 0..len {
        if i >= fast_period {
            fast_sum += input[i] - input[i - fast_period];
        }
        if i >= slow_period {
            slow_sum += input[i] - input[i - slow_period];
        }
        if i >= slow_start {
            let fast = if i == fast_start || i > fast_start {
                fast_sum / fast_period as f64
            } else {
                f64::NAN
            };
            if !fast.is_nan() {
                macd_line[i] = fast - slow_sum / slow_period as f64;
            }
        }
    }

    let signal_start = slow_start + signal_period - 1;
    let mut signal = vec![f64::NAN; len];
    let mut hist = vec![f64::NAN; len];
    let mut signal_sum = macd_line[slow_start..=signal_start].iter().sum::<f64>();
    signal[signal_start] = signal_sum / signal_period as f64;
    hist[signal_start] = macd_line[signal_start] - signal[signal_start];
    for i in signal_start + 1..len {
        signal_sum += macd_line[i] - macd_line[i - signal_period];
        signal[i] = signal_sum / signal_period as f64;
        hist[i] = macd_line[i] - signal[i];
    }
    macd_line[..signal_start].fill(f64::NAN);

    Ok(MacdResult {
        macd: Array1::from_vec(macd_line),
        signal: Array1::from_vec(signal),
        hist: Array1::from_vec(hist),
    })
}

pub fn macdext(
    input: &[f64],
    fast_period: usize,
    fast_ma_type: MaType,
    slow_period: usize,
    slow_ma_type: MaType,
    signal_period: usize,
    signal_ma_type: MaType,
) -> Result<MacdResult> {
    if fast_ma_type == MaType::Sma && slow_ma_type == MaType::Sma && signal_ma_type == MaType::Sma {
        return macdext_sma(input, fast_period, slow_period, signal_period);
    }
    let fast_ma = crate::indicators::overlap::ma(input, fast_period, fast_ma_type)?;
    let slow_ma = crate::indicators::overlap::ma(input, slow_period, slow_ma_type)?;

    let len = input.len();
    let mut macd_line = init_output(len);
    for i in 0..len {
        if !fast_ma[i].is_nan() && !slow_ma[i].is_nan() {
            macd_line[i] = fast_ma[i] - slow_ma[i];
        }
    }

    let macd_vec: Vec<f64> = macd_line
        .iter()
        .map(|&x| if x.is_nan() { 0.0 } else { x })
        .collect();
    let signal = crate::indicators::overlap::ma(&macd_vec, signal_period, signal_ma_type)?;

    let mut hist = init_output(len);
    for i in 0..len {
        if !macd_line[i].is_nan() && !signal[i].is_nan() {
            hist[i] = macd_line[i] - signal[i];
        }
    }

    Ok(MacdResult {
        macd: macd_line,
        signal,
        hist,
    })
}

/// MACD with fixed 12/26/9 parameters (MACDFIX)
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close: Vec<f64> = (1..=40).map(|x| x as f64).collect();
/// let result = indicators::macdfix(&close).unwrap();
/// assert_eq!(result.macd.len(), 40);
/// ```
pub fn macdfix(input: &[f64]) -> Result<MacdResult> {
    macdfix_with_signal(input, 9)
}

/// MACDFIX with an explicit signal period, matching TA-Lib's optional
/// `signalperiod` argument while keeping `macdfix`'s historical default.
pub fn macdfix_with_signal(input: &[f64], signal_period: usize) -> Result<MacdResult> {
    if signal_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "signal_period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), 26 + signal_period - 1)?;
    let len = input.len();
    let mut macd_line = crate::utils::uninit_output(len);
    let mut signal = crate::utils::uninit_output(len);
    let mut hist = crate::utils::uninit_output(len);
    macdfix_kernel_into(input, signal_period, &mut macd_line, &mut signal, &mut hist);
    Ok(MacdResult {
        macd: Array1::from_vec(macd_line),
        signal: Array1::from_vec(signal),
        hist: Array1::from_vec(hist),
    })
}

/// Zero-copy MACDFIX kernel for bindings that already own the three output
/// buffers.  The recurrence is kept separate from the allocating API so the
/// compatibility layer does not materialize an intermediate `MacdResult`.
pub fn macdfix_into(
    input: &[f64],
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    hist: &mut [f64],
) -> Result<()> {
    if signal_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "signal_period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), 26 + signal_period - 1)?;
    if macd_line.len() != input.len() || signal.len() != input.len() || hist.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output slices".to_string(),
            constraint: "must each have the same length as input".to_string(),
        });
    }
    macdfix_kernel_into(input, signal_period, macd_line, signal, hist);
    Ok(())
}

#[inline]
fn macdfix_kernel_into(
    input: &[f64],
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    hist: &mut [f64],
) {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("fma") {
        unsafe { macdfix_kernel_fma(input, signal_period, macd_line, signal, hist) };
        return;
    }

    let mut slow_sum = 0.0;
    for &value in &input[..26] {
        slow_sum += value;
    }
    let mut fast_sum = 0.0;
    for &value in &input[14..26] {
        fast_sum += value;
    }
    let mut fast = fast_sum / 12.0;
    let mut slow = slow_sum / 26.0;
    let first_output = 25 + signal_period - 1;
    macd_line[..first_output].fill(f64::NAN);
    signal[..first_output].fill(f64::NAN);
    hist[..first_output].fill(f64::NAN);
    let signal_k = 2.0 / (signal_period as f64 + 1.0);
    let mut signal_seed = 0.0;
    let mut signal_value = 0.0;
    for (i, &value) in input.iter().enumerate().skip(25) {
        if i >= 26 {
            fast = (value - fast) * 0.15 + fast;
            slow = (value - slow) * 0.075 + slow;
        }
        let macd_value = fast - slow;
        if i < first_output {
            signal_seed += macd_value;
            continue;
        }

        macd_line[i] = macd_value;
        if i == first_output {
            signal_value = (signal_seed + macd_value) / signal_period as f64;
        } else {
            signal_value = (macd_value - signal_value) * signal_k + signal_value;
        }
        signal[i] = signal_value;
        hist[i] = macd_value - signal_value;
    }
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn macdfix_kernel_fma(
    input: &[f64],
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    hist: &mut [f64],
) {
    let len = input.len();
    let mut slow_sum = 0.0;
    for &value in &input[..26] {
        slow_sum += value;
    }
    let mut fast_sum = 0.0;
    for &value in &input[14..26] {
        fast_sum += value;
    }
    let mut fast = fast_sum / 12.0;
    let mut slow = slow_sum / 26.0;
    let first_output = 25 + signal_period - 1;
    macd_line[..first_output].fill(f64::NAN);
    signal[..first_output].fill(f64::NAN);
    hist[..first_output].fill(f64::NAN);
    let signal_k = 2.0 / (signal_period as f64 + 1.0);
    let signal_decay = 1.0 - signal_k;
    let mut signal_seed = 0.0;
    let mut signal_value = 0.0;

    for i in 25..len {
        let value = input[i];
        if i >= 26 {
            fast = fast.mul_add(0.85, value * 0.15);
            slow = slow.mul_add(0.925, value * 0.075);
        }
        let macd_value = fast - slow;
        if i < first_output {
            signal_seed += macd_value;
            continue;
        }

        macd_line[i] = macd_value;
        if i == first_output {
            signal_value = (signal_seed + macd_value) / signal_period as f64;
        } else {
            signal_value = signal_value.mul_add(signal_decay, macd_value * signal_k);
        }
        signal[i] = signal_value;
        hist[i] = macd_value - signal_value;
    }
}

// ---------------------------------------------------------------------------
// _into zero-copy API variants
// ---------------------------------------------------------------------------

/// MACD zero-copy variant: writes (macd_line, signal, histogram) into pre-allocated slices.
///
/// This is a re-implementation of `macd()` that writes directly into the
/// caller-provided buffers, avoiding the three `Array1` allocations that
/// the array-returning version requires. Use this in hot loops
/// (walk-forward / live trading) to eliminate per-call allocation overhead.
pub fn macd_into(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    histogram: &mut [f64],
) -> Result<()> {
    if fast_period == 0 || slow_period == 0 || signal_period == 0 || fast_period >= slow_period {
        return Err(TaError::InvalidParameter {
            name: "periods".to_string(),
            constraint: "fast/slow/signal periods must be greater than 0 and fast < slow"
                .to_string(),
        });
    }
    if let Some(idx) = crate::math::simd_ops::simd_first_non_finite(input) {
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {idx}"),
        });
    }
    validate_input(input.len(), slow_period)?;
    let len = input.len();
    if macd_line.len() != len || signal.len() != len || histogram.len() != len {
        return Err(TaError::InvalidParameter {
            name: "output slices".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    macd_fused_kernel(
        input,
        fast_period,
        slow_period,
        signal_period,
        macd_line,
        signal,
        histogram,
    );
    Ok(())
}

/// Public-boundary MACD kernel using the AVX2/FMA four-sample EMA block.
///
/// The regular [`macd_into`] path remains the numerically stable scalar/FMA
/// implementation used by formulas and Rust callers. Python's owned-array
/// fast path can use this equivalent recurrence for the two MACD EMAs and
/// the signal EMA, avoiding three long scalar dependency chains.
pub fn macd_fast_into(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    histogram: &mut [f64],
) -> Result<()> {
    if fast_period == 0 || slow_period == 0 || signal_period == 0 || fast_period >= slow_period {
        return Err(TaError::InvalidParameter {
            name: "periods".to_string(),
            constraint: "fast/slow/signal periods must be greater than 0 and fast < slow"
                .to_string(),
        });
    }
    if let Some(idx) = crate::math::simd_ops::simd_first_non_finite(input) {
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {idx}"),
        });
    }
    validate_input(input.len(), slow_period)?;
    if macd_line.len() != input.len()
        || signal.len() != input.len()
        || histogram.len() != input.len()
    {
        return Err(TaError::InvalidParameter {
            name: "output slices".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if crate::math::simd_kernels::avx2_fma_available()
        && input.len() >= slow_period.saturating_add(8)
    {
        // SAFETY: the runtime dispatch above checks the target features, and
        // all slices have equal lengths and satisfy the period preconditions.
        unsafe {
            return macd_fast_avx2_impl(
                input,
                fast_period,
                slow_period,
                signal_period,
                macd_line,
                signal,
                histogram,
            );
        }
    }

    macd_into(
        input,
        fast_period,
        slow_period,
        signal_period,
        macd_line,
        signal,
        histogram,
    )
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn macd_fast_avx2_impl(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
    macd_line: &mut [f64],
    signal: &mut [f64],
    histogram: &mut [f64],
) -> Result<()> {
    let len = input.len();
    let macd_start = slow_period - 1;
    let signal_start = macd_start + signal_period - 1;
    let warmup_end = signal_start.min(len);
    // The NumPy-owned outputs are uninitialized. Only the warm-up prefix is
    // NaN in the public result; clearing the full arrays here writes most of
    // three large outputs a second time before the recurrence overwrites them.
    macd_line[..warmup_end].fill(f64::NAN);
    signal[..warmup_end].fill(f64::NAN);
    histogram[..warmup_end].fill(f64::NAN);
    if len <= signal_start {
        return Ok(());
    }

    let fast_k = 2.0 / (fast_period as f64 + 1.0);
    let slow_k = 2.0 / (slow_period as f64 + 1.0);
    let signal_k = 2.0 / (signal_period as f64 + 1.0);

    let offset = slow_period - fast_period;
    let mut slow_sum = 0.0;
    for &value in &input[..offset] {
        slow_sum += value;
    }
    let mut fast_sum = 0.0;
    for &value in &input[offset..slow_period] {
        fast_sum += value;
        slow_sum += value;
    }

    let mut previous_fast = fast_sum / fast_period as f64;
    let mut previous_slow = slow_sum / slow_period as f64;
    let mut signal_sum = previous_fast - previous_slow;

    // The short MACD seed needed by the signal EMA is accumulated as scalars.
    // Keep it out of the output array, which is NaN over this whole prefix.
    let mut index = slow_period;
    while index <= signal_start {
        let value = input[index];
        previous_fast = (value - previous_fast).mul_add(fast_k, previous_fast);
        previous_slow = (value - previous_slow).mul_add(slow_k, previous_slow);
        signal_sum += previous_fast - previous_slow;
        index += 1;
    }
    macd_line[signal_start] = previous_fast - previous_slow;

    while index + 4 <= len {
        let fast_values = unsafe {
            crate::math::simd_kernels::ema_block4_avx2(
                input.as_ptr().add(index),
                previous_fast,
                fast_k,
            )
        };
        let slow_values = unsafe {
            crate::math::simd_kernels::ema_block4_avx2(
                input.as_ptr().add(index),
                previous_slow,
                slow_k,
            )
        };
        for lane in 0..4 {
            macd_line[index + lane] = fast_values[lane] - slow_values[lane];
        }
        previous_fast = fast_values[3];
        previous_slow = slow_values[3];
        index += 4;
    }
    while index < len {
        let value = input[index];
        previous_fast = (value - previous_fast).mul_add(fast_k, previous_fast);
        previous_slow = (value - previous_slow).mul_add(slow_k, previous_slow);
        macd_line[index] = previous_fast - previous_slow;
        index += 1;
    }

    let mut previous_signal = signal_sum / signal_period as f64;
    signal[signal_start] = previous_signal;
    histogram[signal_start] = macd_line[signal_start] - previous_signal;

    let mut signal_index = signal_start + 1;
    while signal_index + 4 <= len {
        let values = unsafe {
            crate::math::simd_kernels::ema_block4_avx2(
                macd_line.as_ptr().add(signal_index),
                previous_signal,
                signal_k,
            )
        };
        for lane in 0..4 {
            signal[signal_index + lane] = values[lane];
            histogram[signal_index + lane] = macd_line[signal_index + lane] - values[lane];
        }
        previous_signal = values[3];
        signal_index += 4;
    }
    while signal_index < len {
        previous_signal =
            (macd_line[signal_index] - previous_signal).mul_add(signal_k, previous_signal);
        signal[signal_index] = previous_signal;
        histogram[signal_index] = macd_line[signal_index] - previous_signal;
        signal_index += 1;
    }
    Ok(())
}

/// MACD line-only zero-copy variant used by scalar formula projections.
///
/// Formula `MACD` returns the DIF/MACD line, not the signal or histogram. This
/// kernel therefore avoids allocating two unused companion series while
/// preserving the same TA-Lib seed and public lookback as [`macd`].
pub fn macd_line_into(
    input: &[f64],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
    output: &mut [f64],
) -> Result<()> {
    if fast_period == 0 || slow_period == 0 || signal_period == 0 || fast_period >= slow_period {
        return Err(TaError::InvalidParameter {
            name: "periods".to_string(),
            constraint: "fast/slow/signal periods must be greater than 0 and fast < slow"
                .to_string(),
        });
    }
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    if let Some(idx) = crate::math::simd_ops::simd_first_non_finite(input) {
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {idx}"),
        });
    }
    let lookback = slow_period
        .checked_add(signal_period)
        .and_then(|value| value.checked_sub(2))
        .ok_or_else(|| TaError::InvalidParameter {
            name: "periods".to_string(),
            constraint: "periods must not overflow".to_string(),
        })?;
    validate_input(input.len(), lookback + 1)?;

    output.fill(f64::NAN);
    let fast_k = 2.0 / (fast_period as f64 + 1.0);
    let slow_k = 2.0 / (slow_period as f64 + 1.0);
    let offset = slow_period - fast_period;
    let mut slow_sum = 0.0;
    for i in 0..offset {
        slow_sum += input[i];
    }
    let mut fast_sum = 0.0;
    for i in offset..slow_period {
        fast_sum += input[i];
        slow_sum += input[i];
    }

    let macd_start = slow_period - 1;
    let mut prev_slow = slow_sum / slow_period as f64;
    let mut prev_fast = fast_sum / fast_period as f64;
    output[macd_start] = prev_fast - prev_slow;
    for i in slow_period..input.len() {
        let value = input[i];
        prev_fast = (value - prev_fast) * fast_k + prev_fast;
        prev_slow = (value - prev_slow) * slow_k + prev_slow;
        output[i] = prev_fast - prev_slow;
    }

    // The MACD values used to seed the signal line are internal state and are
    // not part of the public output contract.
    let signal_start = macd_start + signal_period - 1;
    output[macd_start..signal_start].fill(f64::NAN);
    Ok(())
}
