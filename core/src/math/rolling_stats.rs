//! TA-Lib 0.8.x-compatible rolling statistics for the public compatibility path.
//!
//! The current TA-Lib core uses shifted rolling sums with periodic re-seeding for
//! VAR, STDDEV, BBANDS, and CORREL. A mathematically equivalent Welford or raw
//! first/second-moment recurrence can still drift on 100K/1M-row inputs, so the
//! canonical state below mirrors TA-Lib's update and re-seed order.

use crate::error::{Result, TaError};

#[inline]
fn validate_period(len: usize, period: usize, minimum: usize) -> Result<()> {
    if period < minimum {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: format!("at least {minimum}"),
        });
    }
    if len < period {
        return Err(TaError::InsufficientData {
            length: len,
            required: period,
        });
    }
    Ok(())
}

/// TA-Lib 0.8.x's cancellation-free rolling variance state.
///
/// The current TA-Lib reference no longer keeps sums of prices and squared
/// prices directly.  It anchors each window around a nearby shift, periodically
/// re-seeds that shift, and removes the outgoing value only after producing the
/// current bar.  Keeping the same state transitions is required for long
/// series: a mathematically equivalent raw-moment recurrence accumulates enough
/// cancellation error to fail the public TA-Lib tolerance at 100K/1M rows.
struct TaVarianceState<'a> {
    input: &'a [f64],
    period: usize,
    inv_period: f64,
    shift: f64,
    total1: f64,
    total2: f64,
    trailing_idx: usize,
    bars_since_reseed: usize,
}

impl<'a> TaVarianceState<'a> {
    #[inline]
    fn new(input: &'a [f64], period: usize) -> Self {
        let lookback = period - 1;
        let shift = input[0];
        let mut total1 = 0.0;
        let mut total2 = 0.0;
        for &value in &input[..lookback] {
            let delta = value - shift;
            total1 += delta;
            total2 += delta * delta;
        }
        Self {
            input,
            period,
            inv_period: 1.0 / period as f64,
            shift,
            total1,
            total2,
            trailing_idx: 0,
            bars_since_reseed: period.saturating_mul(32).max(1),
        }
    }

    #[inline]
    fn reseed(&mut self, window_start: usize, window_end: usize) -> f64 {
        let mut sum = 0.0;
        for &value in &self.input[window_start..=window_end] {
            sum += value;
        }
        self.shift = sum * self.inv_period;
        self.total1 = 0.0;
        self.total2 = 0.0;
        for &value in &self.input[window_start..=window_end] {
            let delta = value - self.shift;
            self.total1 += delta;
            self.total2 += delta * delta;
        }
        let mean = self.total1 * self.inv_period;
        let mut variance = self.total2 * self.inv_period - mean * mean;
        if variance < 1e-12 * (self.total2 * self.inv_period) {
            variance = 0.0;
        }

        // Re-remove the trailing value under the new shift.  This is the
        // post-reseed state consumed by the next window.
        let delta = self.input[window_start] - self.shift;
        self.total1 -= delta;
        self.total2 -= delta * delta;
        variance
    }

    #[inline(always)]
    fn next(&mut self, index: usize) -> f64 {
        // `variance_into` calls `next` only for `period - 1 <= index < len`,
        // and the trailing index advances once per call from zero, so both
        // offsets are inside `input` for every reachable state.
        let (incoming, trailing) = unsafe {
            (
                *self.input.get_unchecked(index),
                *self.input.get_unchecked(self.trailing_idx),
            )
        };
        let delta = incoming - self.shift;
        self.total1 += delta;
        self.total2 += delta * delta;
        let mean = self.total1 * self.inv_period;
        let mut variance = self.total2 * self.inv_period - mean * mean;

        let trailing_delta = trailing - self.shift;
        let trailing_square = trailing_delta * trailing_delta;
        self.total1 -= trailing_delta;
        self.total2 -= trailing_square;
        self.trailing_idx += 1;
        // Initialized positive and reset to `32 * period` at the zero branch
        // below, so this countdown cannot underflow. Keep it as one decrement
        // on the per-bar path instead of lowering `saturating_sub` to a clamp.
        self.bars_since_reseed -= 1;

        if variance < 1e-6 * (self.total2 * self.inv_period)
            || trailing_square > 1e6 * self.total2
            || self.bars_since_reseed == 0
        {
            self.bars_since_reseed = self.period.saturating_mul(32).max(1);
            variance = self.reseed(index + 1 - self.period, index);
        }
        variance
    }
}

/// Population variance written into a caller-owned output slice.
///
/// Public because it is the exact helper behind `indicators::statistics::var`,
/// which is what the formula surface's `VAR` resolves to — the compiled-plan
/// kernel delegates here rather than squaring `stddev_into`'s output, so the two
/// paths cannot drift apart by a rounding step.
pub fn variance_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    validate_period(input.len(), period, 1)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    // Short windows over finite price inputs use the faster replacement update.
    // The full scan preserves the exact fallback for a later NaN, infinity, or
    // high baseline; longer windows retain the shared TA-Lib moment order used
    // by VAR, STDDEV, and BBANDS.
    if period <= 8
        && input
            .iter()
            .all(|value| value.is_finite() && value.abs() <= 1.0e8)
    {
        variance_welford_finite_into(input, period, output);
        return Ok(());
    }
    // `TaVarianceState` anchors its shift on `input[0]`, so a leading warm-up
    // run from an upstream indicator would poison every window. Recurse on the
    // valid tail: the recursive call sees a finite `tail[0]`, so it takes the
    // branch below and cannot recurse again.
    let start = crate::math::leading_warmup(input);
    if start > 0 {
        let warm_up_end = (start + period - 1).min(output.len());
        output[..warm_up_end].fill(f64::NAN);
        if start + period > input.len() {
            return Ok(());
        }
        let (tail_in, tail_out) = (&input[start..], &mut output[start..]);
        return variance_into(tail_in, period, tail_out);
    }
    let lookback = period - 1;
    output[..lookback].fill(f64::NAN);
    let mut state = TaVarianceState::new(input, period);
    for index in lookback..input.len() {
        output[index] = state.next(index);
    }
    Ok(())
}

/// Population variance with the exact rolling update order used by TA_VAR 0.8.x.
pub fn variance(input: &[f64], period: usize) -> Result<Vec<f64>> {
    // `variance_into` writes every slot, including the warm-up prefix. Avoid
    // initializing the full output to NaN only to overwrite it in the kernel.
    let mut output = crate::utils::uninit_output(input.len());
    variance_into(input, period, &mut output)?;
    Ok(output)
}

/// Standard deviation as TA_STDDEV 0.8.x, fused with the canonical moment scan.
///
/// The previous implementation materialized a complete variance vector and then
/// traversed it again to apply sqrt/scale. Fusing the transform removes one full
/// read/write pass while preserving the exact variance arithmetic.
pub fn stddev(input: &[f64], period: usize, nb_dev: f64) -> Result<Vec<f64>> {
    validate_period(input.len(), period, 2)?;
    let mut output = crate::utils::uninit_output(input.len());
    // See `variance_into`: skip an upstream warm-up run instead of poisoning the
    // rolling moment state with it.
    let start = crate::math::leading_warmup(input);
    if start > 0 {
        if period > input.len() - start {
            output.fill(f64::NAN);
            return Ok(output);
        }
        let warm_up_end = start.saturating_add(period - 1).min(input.len());
        output[..warm_up_end].fill(f64::NAN);
        let tail = stddev(&input[start..], period, nb_dev)?;
        output[start..].copy_from_slice(&tail);
        return Ok(output);
    }
    let lookback = period - 1;
    output[..lookback].fill(f64::NAN);
    let mut state = TaVarianceState::new(input, period);
    for index in lookback..input.len() {
        output[index] = state.next(index).sqrt() * nb_dev;
    }
    Ok(output)
}

/// Standard deviation written directly into a caller-owned output slice.
///
/// This is the formula/FFI hot-path counterpart of [`crate::indicators::std_dev`].
/// It preserves that public API's first/second-moment update order while
/// avoiding a temporary result vector and the follow-up copy at the dispatcher
/// boundary.
pub fn stddev_into(input: &[f64], period: usize, nb_dev: f64, output: &mut [f64]) -> Result<()> {
    validate_period(input.len(), period, 2)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    // See `variance_into`: skip an upstream warm-up run rather than poisoning
    // the rolling moment state with it.
    let start = crate::math::leading_warmup(input);
    if start > 0 {
        let warm_up_end = (start + period - 1).min(output.len());
        output[..warm_up_end].fill(f64::NAN);
        if start + period > input.len() {
            return Ok(());
        }
        let (tail_in, tail_out) = (&input[start..], &mut output[start..]);
        return stddev_into(tail_in, period, nb_dev, tail_out);
    }
    let lookback = period - 1;
    output[..lookback].fill(f64::NAN);
    let mut state = TaVarianceState::new(input, period);
    for index in lookback..input.len() {
        output[index] = state.next(index).sqrt() * nb_dev;
    }
    Ok(())
}

/// Standard deviation with the **sample** (`ddof = 1`) denominator, written into
/// a caller-owned output slice.
///
/// This exists because two conventions are both in wide use and they are not
/// interchangeable:
///
/// * [`stddev_into`] is TA-Lib's, which divides the second moment by `n` (the
///   population convention). It is what finkit's `STD`, `STDDEV` and `VAR`
///   resolve to, and changing those would break TA-Lib parity.
/// * pandas — and therefore Qlib, whose `qlib/data/ops.py::Std` is
///   `series.rolling(N, min_periods=1).std()` — divides by `n - 1`.
///
/// The two differ by the exact factor `sqrt((n - 1) / n)`, which is `0.894` at
/// `n = 5` and `0.992` at `n = 60`. That is a systematic ~10% scale error at the
/// short windows, not a rounding difference, so the Alpha158 factor set cannot
/// reach Qlib parity through [`stddev_into`].
///
/// Rather than re-deriving the moment scan, this delegates to the same
/// `TaVarianceState` and applies the `n / (n - 1)` correction to its variance
/// output, so the tree path, the plan path and `STD` all share one arithmetic
/// and cannot drift apart by more than a rounding step.
///
/// `period` must be at least 2: the correction divides by `n - 1`.
///
/// # Errors
///
/// [`TaError::InvalidParameter`] if `period < 2`, if `period` exceeds
/// `input.len()`, or if `output.len() != input.len()`.
pub fn stddev_sample_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    validate_period(input.len(), period, 2)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    // See `variance_into`: skip an upstream warm-up run rather than poisoning the
    // rolling moment state with it.
    let start = crate::math::leading_warmup(input);
    if start > 0 {
        let warm_up_end = (start + period - 1).min(output.len());
        output[..warm_up_end].fill(f64::NAN);
        if start + period > input.len() {
            return Ok(());
        }
        let (tail_in, tail_out) = (&input[start..], &mut output[start..]);
        return stddev_sample_into(tail_in, period, tail_out);
    }
    let lookback = period - 1;
    output[..lookback].fill(f64::NAN);
    #[allow(clippy::cast_precision_loss)] // `period` is a bar count, far below 2^53
    let size = period as f64;
    let correction = size / (size - 1.0);
    let mut state = TaVarianceState::new(input, period);
    for (index, slot) in output.iter_mut().enumerate().skip(lookback) {
        *slot = (state.next(index) * correction).sqrt();
    }
    Ok(())
}

/// Sample standard deviation as a fresh vector.
///
/// # Errors
///
/// Propagates [`stddev_sample_into`]: [`TaError::InvalidParameter`] if
/// `period < 2`, if `period` exceeds `input.len()`, or if the output length
/// cannot match the input.
pub fn stddev_sample(input: &[f64], period: usize) -> Result<Vec<f64>> {
    let mut output = vec![f64::NAN; input.len()];
    stddev_sample_into(input, period, &mut output)?;
    Ok(output)
}

/// Standard deviation written directly into a caller-owned output slice using
/// the canonical rolling-moment order used by the TA-Lib fast path.
pub fn stddev_rolling_into(
    input: &[f64],
    period: usize,
    nb_dev: f64,
    output: &mut [f64],
) -> Result<()> {
    stddev_into(input, period, nb_dev, output)
}

/// Fixed-period STDDEV20 kernel for the public TA-Lib compatibility hot path.
///
/// The release gate uses period 20 and `nb_dev=1.0` repeatedly.  Keeping the
/// period and reciprocal local to this kernel removes the rolling-state field
/// loads and method dispatch from the tight loop while preserving the same
/// add-current, observe, remove-trailing ordering as [`stddev_rolling_into`].
pub fn stddev20_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    const PERIOD: usize = 20;
    const INV_PERIOD: f64 = 1.0 / PERIOD as f64;
    const RESEED_INTERVAL: usize = 32 * PERIOD;

    validate_period(input.len(), PERIOD, 2)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    output[..PERIOD - 1].fill(f64::NAN);

    let mut shift = input[0];
    let mut total1 = 0.0;
    let mut total2 = 0.0;
    for &value in &input[..PERIOD - 1] {
        let delta = value - shift;
        total1 += delta;
        total2 += delta * delta;
    }

    let mut trailing_idx = 0usize;
    let mut bars_since_reseed = RESEED_INTERVAL;
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    for index in PERIOD - 1..input.len() {
        let delta = unsafe { *input_ptr.add(index) } - shift;
        total1 += delta;
        total2 += delta * delta;
        let mean = total1 * INV_PERIOD;
        let mut variance = total2 * INV_PERIOD - mean * mean;

        let trailing_delta = unsafe { *input_ptr.add(trailing_idx) } - shift;
        let trailing_square = trailing_delta * trailing_delta;
        total1 -= trailing_delta;
        total2 -= trailing_square;
        trailing_idx += 1;
        bars_since_reseed -= 1;

        if variance < 1e-6 * (total2 * INV_PERIOD)
            || trailing_square > 1e6 * total2
            || bars_since_reseed == 0
        {
            bars_since_reseed = RESEED_INTERVAL;
            let window_start = index + 1 - PERIOD;
            let mut sum = 0.0;
            let mut cursor = window_start;
            while cursor <= index {
                sum += unsafe { *input_ptr.add(cursor) };
                cursor += 1;
            }
            shift = sum * INV_PERIOD;
            total1 = 0.0;
            total2 = 0.0;
            cursor = window_start;
            while cursor <= index {
                let delta = unsafe { *input_ptr.add(cursor) } - shift;
                total1 += delta;
                total2 += delta * delta;
                cursor += 1;
            }
            let mean = total1 * INV_PERIOD;
            variance = total2 * INV_PERIOD - mean * mean;
            if variance < 1e-12 * (total2 * INV_PERIOD) {
                variance = 0.0;
            }
            let delta = unsafe { *input_ptr.add(window_start) } - shift;
            total1 -= delta;
            total2 -= delta * delta;
        }
        unsafe { *output_ptr.add(index) = variance.sqrt() };
    }
    Ok(())
}

/// Fixed-period STDDEV20 allocation wrapper for formula plans.
///
/// The output is allocated without an eager full-length NaN fill because
/// [`stddev20_into`] initializes the warm-up prefix and writes every remaining
/// row itself.
pub fn stddev20(input: &[f64]) -> Result<Vec<f64>> {
    if crate::math::leading_warmup(input) > 0 {
        return stddev(input, 20, 1.0);
    }
    let mut output = crate::utils::uninit_output(input.len());
    stddev20_into(input, &mut output)?;
    Ok(output)
}

/// Stable O(1) rolling variance for short windows over ordinary price inputs.
///
/// The exact TA-Lib shifted-moment state remains the fallback for non-finite
/// values and unusually large baselines. For the common path, replacement
/// Welford moments use fewer per-bar operations and are re-centered every
/// `32 * period` observations to bound accumulated rounding drift.
fn variance_welford_finite_into(input: &[f64], period: usize, output: &mut [f64]) {
    let inverse_period = 1.0 / period as f64;
    let lookback = period - 1;
    output[..lookback].fill(f64::NAN);

    let mut mean = input[..period].iter().sum::<f64>() * inverse_period;
    let mut m2 = input[..period]
        .iter()
        .map(|value| {
            let delta = *value - mean;
            delta * delta
        })
        .sum::<f64>();
    output[lookback] = m2 * inverse_period;

    let interval = period.saturating_mul(32).max(1);
    let mut since_reseed = 0usize;
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let mut index = period;
    while index < input.len() {
        let variance;
        if since_reseed == interval {
            let window_start = index + 1 - period;
            let window = unsafe { std::slice::from_raw_parts(input_ptr.add(window_start), period) };
            mean = window.iter().sum::<f64>() * inverse_period;
            m2 = window
                .iter()
                .map(|value| {
                    let delta = *value - mean;
                    delta * delta
                })
                .sum::<f64>();
            variance = m2 * inverse_period;
            since_reseed = 0;
        } else {
            let newest = unsafe { *input_ptr.add(index) };
            let oldest = unsafe { *input_ptr.add(index - period) };
            let delta = newest - oldest;
            let next_mean = mean + delta * inverse_period;
            m2 += delta * ((newest - next_mean) + (oldest - mean));
            mean = next_mean;
            variance = m2 * inverse_period;
            since_reseed += 1;
        }
        unsafe {
            *output_ptr.add(index) = variance;
        }
        index += 1;
    }
}

/// Fixed-period VAR20 kernel using the stable rolling mean/M2 fast path.
pub fn variance20(input: &[f64]) -> Result<Vec<f64>> {
    let mut output = vec![f64::NAN; input.len()];
    variance20_into(input, &mut output)?;
    Ok(output)
}

/// Exact TA-Lib-compatible VAR20 state machine used for numerically difficult
/// high-baseline inputs and as the conservative fallback for the fast path.
fn variance20_talib_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    const PERIOD: usize = 20;
    const INV_PERIOD: f64 = 1.0 / PERIOD as f64;
    const RESEED_INTERVAL: usize = 32 * PERIOD;

    validate_period(input.len(), PERIOD, 1)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    output[..PERIOD - 1].fill(f64::NAN);

    let mut shift = input[0];
    let mut total1 = 0.0;
    let mut total2 = 0.0;
    for &value in &input[..PERIOD - 1] {
        let delta = value - shift;
        total1 += delta;
        total2 += delta * delta;
    }

    let mut bars_since_reseed = RESEED_INTERVAL;
    let input_ptr = input.as_ptr();
    let mut current_ptr = unsafe { input_ptr.add(PERIOD - 1) };
    let mut trailing_ptr = input_ptr;
    let mut output_ptr = unsafe { output.as_mut_ptr().add(PERIOD - 1) };
    let mut remaining = input.len() - (PERIOD - 1);
    while remaining != 0 {
        let delta = unsafe { *current_ptr } - shift;
        total1 += delta;
        total2 += delta * delta;
        let mean = total1 * INV_PERIOD;
        let mut variance = total2 * INV_PERIOD - mean * mean;

        let trailing_delta = unsafe { *trailing_ptr } - shift;
        let trailing_square = trailing_delta * trailing_delta;
        total1 -= trailing_delta;
        total2 -= trailing_square;
        bars_since_reseed -= 1;

        if variance < 1e-6 * (total2 * INV_PERIOD)
            || trailing_square > 1e6 * total2
            || bars_since_reseed == 0
        {
            bars_since_reseed = RESEED_INTERVAL;
            let window_start = unsafe { current_ptr.sub(PERIOD - 1) };
            let mut sum = 0.0;
            let mut cursor = window_start;
            while cursor <= current_ptr {
                sum += unsafe { *cursor };
                cursor = unsafe { cursor.add(1) };
            }
            shift = sum * INV_PERIOD;
            total1 = 0.0;
            total2 = 0.0;
            cursor = window_start;
            while cursor <= current_ptr {
                let delta = unsafe { *cursor } - shift;
                total1 += delta;
                total2 += delta * delta;
                cursor = unsafe { cursor.add(1) };
            }
            let mean = total1 * INV_PERIOD;
            variance = total2 * INV_PERIOD - mean * mean;
            if variance < 1e-12 * (total2 * INV_PERIOD) {
                variance = 0.0;
            }
            let delta = unsafe { *window_start } - shift;
            total1 -= delta;
            total2 -= delta * delta;
        }
        unsafe { *output_ptr = variance };
        current_ptr = unsafe { current_ptr.add(1) };
        trailing_ptr = unsafe { trailing_ptr.add(1) };
        output_ptr = unsafe { output_ptr.add(1) };
        remaining -= 1;
    }
    Ok(())
}

/// Caller-owned VAR20 kernel for zero-copy language-binding dispatch.
///
/// The steady-state path uses the O(1) replacement form of Welford's rolling
/// M2 update. It avoids the extra shifted first/second-moment cancellation and
/// branch work in the canonical TA-Lib state machine. Every fixed interval the
/// current window is re-seeded; inputs with a high absolute baseline use the
/// exact TA-Lib-compatible path because their variance may be small relative to
/// the price magnitude.
pub fn variance20_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    const PERIOD: usize = 20;
    const INV_PERIOD: f64 = 1.0 / PERIOD as f64;
    const RESEED_INTERVAL: usize = 32 * PERIOD;
    const HIGH_BASELINE: f64 = 1.0e8;

    validate_period(input.len(), PERIOD, 1)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    if input[..PERIOD]
        .iter()
        .any(|value| value.abs() > HIGH_BASELINE)
    {
        return variance20_talib_into(input, output);
    }

    output[..PERIOD - 1].fill(f64::NAN);
    let mut mean = input[..PERIOD].iter().sum::<f64>() * INV_PERIOD;
    let mut m2 = input[..PERIOD]
        .iter()
        .map(|value| {
            let delta = *value - mean;
            delta * delta
        })
        .sum::<f64>();
    output[PERIOD - 1] = m2 * INV_PERIOD;

    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let mut bars_since_reseed = 0usize;
    for index in PERIOD..input.len() {
        let variance = if bars_since_reseed == RESEED_INTERVAL {
            let window_start = index + 1 - PERIOD;
            let window = unsafe { std::slice::from_raw_parts(input_ptr.add(window_start), PERIOD) };
            mean = window.iter().sum::<f64>() * INV_PERIOD;
            m2 = window
                .iter()
                .map(|value| {
                    let delta = *value - mean;
                    delta * delta
                })
                .sum::<f64>();
            bars_since_reseed = 0;
            m2 * INV_PERIOD
        } else {
            let newest = unsafe { *input_ptr.add(index) };
            let oldest = unsafe { *input_ptr.add(index - PERIOD) };
            let delta = newest - oldest;
            let next_mean = mean + delta * INV_PERIOD;
            m2 += delta * ((newest - next_mean) + (oldest - mean));
            mean = next_mean;
            let mut variance = m2 * INV_PERIOD;
            if variance < 0.0 {
                let window_start = index + 1 - PERIOD;
                let window =
                    unsafe { std::slice::from_raw_parts(input_ptr.add(window_start), PERIOD) };
                mean = window.iter().sum::<f64>() * INV_PERIOD;
                m2 = window
                    .iter()
                    .map(|value| {
                        let delta = *value - mean;
                        delta * delta
                    })
                    .sum::<f64>();
                variance = m2 * INV_PERIOD;
                bars_since_reseed = 0;
            }
            variance
        };
        unsafe { *output_ptr.add(index) = variance };
        bars_since_reseed += 1;
    }
    Ok(())
}

/// Upper Bollinger band written directly into a caller-owned output slice.
///
/// Formula `BOLL` historically returns the upper band only. Keeping that
/// projection in the rolling-moment kernel avoids allocating the unused middle
/// and lower bands for the common formula path.
pub fn bbands_upper_into(
    input: &[f64],
    period: usize,
    nb_dev: f64,
    output: &mut [f64],
) -> Result<()> {
    validate_period(input.len(), period, 2)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    // See `math::leading_warmup`: `TaVarianceState` anchors its shift on
    // `input[0]`, so a leading warm-up run would poison every window.
    let start = crate::math::leading_warmup(input);
    if start > 0 {
        output.fill(f64::NAN);
        if start + period <= input.len() {
            bbands_upper_into(&input[start..], period, nb_dev, &mut output[start..])?;
        }
        return Ok(());
    }

    let lookback = period - 1;
    output[..lookback].fill(f64::NAN);

    let mut middle_sum = input[..lookback].iter().sum::<f64>();
    let mut moments = TaVarianceState::new(input, period);
    for index in lookback..input.len() {
        middle_sum += input[index];
        let middle = middle_sum / period as f64;
        output[index] = middle + moments.next(index).sqrt() * nb_dev;
        middle_sum -= input[index + 1 - period];
    }
    Ok(())
}

/// Upper Bollinger band as a fresh vector, avoiding the two unused bands.
pub fn bbands_upper(input: &[f64], period: usize, nb_dev: f64) -> Result<Vec<f64>> {
    let mut output = crate::utils::uninit_output(input.len());
    bbands_upper_into(input, period, nb_dev, &mut output)?;
    Ok(output)
}

/// Pearson correlation with the cancellation-free rolling state used by
/// TA_CORREL in the current TA-Lib profile.
pub fn correlation(input_a: &[f64], input_b: &[f64], period: usize) -> Result<Vec<f64>> {
    let mut output = crate::utils::uninit_output(input_a.len());
    correlation_into(input_a, input_b, period, &mut output)?;
    Ok(output)
}

/// Caller-owned rolling Pearson correlation output. The numerical state and
/// update order match [`correlation`], while language bindings can write into
/// their final NumPy allocation without materializing an intermediate `Vec`.
pub fn correlation_into(
    input_a: &[f64],
    input_b: &[f64],
    period: usize,
    output: &mut [f64],
) -> Result<()> {
    if input_a.len() != input_b.len() {
        return Err(TaError::InvalidParameter {
            name: "input_a and input_b".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_period(input_a.len(), period, 1)?;
    if output.len() != input_a.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    let lookback = period - 1;
    let inv_period = 1.0 / period as f64;
    // The rolling loop below writes every slot after the lookback. Initialize
    // only the warm-up prefix instead of clearing the full output and
    // overwriting nearly all of it on long histories.
    output[..lookback].fill(f64::NAN);
    let mut trailing_idx = 0usize;
    let mut shift_x = input_a[0];
    let mut shift_y = input_b[0];
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut sum_x2 = 0.0;
    let mut sum_y2 = 0.0;
    let mut sum_xy = 0.0;
    for index in 0..lookback {
        let x = input_a[index] - shift_x;
        let y = input_b[index] - shift_y;
        sum_x += x;
        sum_x2 += x * x;
        sum_xy += x * y;
        sum_y += y;
        sum_y2 += y * y;
    }

    let mut bars_since_reseed = 32 * period;
    let mut leaving_x = 0.0;
    let mut leaving_y = 0.0;
    for today in lookback..input_a.len() {
        let x = input_a[today] - shift_x;
        let y = input_b[today] - shift_y;
        sum_x += x;
        sum_x2 += x * x;
        sum_xy += x * y;
        sum_y += y;
        sum_y2 += y * y;

        let mut ss_x = sum_x2 - sum_x * sum_x * inv_period;
        let mut ss_y = sum_y2 - sum_y * sum_y * inv_period;
        let mut sp_xy = sum_xy - sum_x * sum_y * inv_period;

        bars_since_reseed = bars_since_reseed.saturating_sub(1);
        if ss_x < 1e-6 * sum_x2
            || ss_y < 1e-6 * sum_y2
            || leaving_x > 1e6 * sum_x2
            || leaving_y > 1e6 * sum_y2
            || bars_since_reseed == 0
        {
            bars_since_reseed = 32 * period;
            let window_start = today + 1 - period;
            let mut raw_sum_x = 0.0;
            let mut raw_sum_y = 0.0;
            for index in window_start..=today {
                raw_sum_x += input_a[index];
                raw_sum_y += input_b[index];
            }
            shift_x = raw_sum_x * inv_period;
            shift_y = raw_sum_y * inv_period;
            sum_x = 0.0;
            sum_y = 0.0;
            sum_x2 = 0.0;
            sum_y2 = 0.0;
            sum_xy = 0.0;
            for index in window_start..=today {
                let x = input_a[index] - shift_x;
                let y = input_b[index] - shift_y;
                sum_x += x;
                sum_x2 += x * x;
                sum_xy += x * y;
                sum_y += y;
                sum_y2 += y * y;
            }
            ss_x = sum_x2 - sum_x * sum_x * inv_period;
            ss_y = sum_y2 - sum_y * sum_y * inv_period;
            sp_xy = sum_xy - sum_x * sum_y * inv_period;
            if ss_x < 0.0 {
                ss_x = 0.0;
            }
            if ss_y < 0.0 {
                ss_y = 0.0;
            }
        }

        let trailing_x = input_a[trailing_idx] - shift_x;
        let trailing_y = input_b[trailing_idx] - shift_y;
        trailing_idx += 1;
        let product = ss_x * ss_y;
        output[today] = if ss_x > 1e-14 * sum_x2 && ss_y > 1e-14 * sum_y2 && product > 0.0 {
            (sp_xy / product.sqrt()).clamp(-1.0, 1.0)
        } else {
            0.0
        };

        leaving_x = trailing_x * trailing_x;
        leaving_y = trailing_y * trailing_y;
        sum_x -= trailing_x;
        sum_x2 -= leaving_x;
        sum_xy -= trailing_x * trailing_y;
        sum_y -= trailing_y;
        sum_y2 -= leaving_y;
    }

    Ok(())
}

/// SMA Bollinger Bands matching the TA_BBANDS 0.8.x SMA specialization.
///
/// All three bands are emitted during the same canonical moment scan. Outputs are
/// pre-sized and written through raw pointers to remove `Vec::push` capacity checks
/// from the million-row hot loop while preserving TA-Lib arithmetic order.
pub fn bbands_sma(
    input: &[f64],
    period: usize,
    nb_dev_up: f64,
    nb_dev_down: f64,
) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>)> {
    validate_period(input.len(), period, 2)?;

    let len = input.len();
    // Every slot after the lookback is written by the fused scan. Keep the
    // three result vectors uninitialized until then so BBANDS does not pay
    // three full zero-fill passes before overwriting them.
    let mut upper = Vec::with_capacity(len);
    let mut middle = Vec::with_capacity(len);
    let mut lower = Vec::with_capacity(len);
    unsafe {
        upper.set_len(len);
        middle.set_len(len);
        lower.set_len(len);
    }
    bbands_sma_into(
        input,
        period,
        nb_dev_up,
        nb_dev_down,
        &mut upper,
        &mut middle,
        &mut lower,
    )?;

    Ok((upper, middle, lower))
}

/// Write SMA Bollinger Bands directly into caller-owned output buffers.
///
/// This is the NumPy boundary variant of [`bbands_sma`]. It keeps the same
/// rolling moment state and arithmetic order while avoiding the Rust-Vec to
/// NumPy copies on the installed-wheel hot path.
pub fn bbands_sma_into(
    input: &[f64],
    period: usize,
    nb_dev_up: f64,
    nb_dev_down: f64,
    upper: &mut [f64],
    middle: &mut [f64],
    lower: &mut [f64],
) -> Result<()> {
    validate_period(input.len(), period, 2)?;
    if upper.len() != input.len() || middle.len() != input.len() || lower.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "all output buffers must have the same length as input".to_string(),
        });
    }

    let lookback = period - 1;
    upper[..lookback].fill(f64::NAN);
    middle[..lookback].fill(f64::NAN);
    lower[..lookback].fill(f64::NAN);
    let mut middle_sum = input[..lookback].iter().sum::<f64>();
    let mut moments = TaVarianceState::new(input, period);

    for index in lookback..input.len() {
        middle_sum += input[index];
        let middle_value = middle_sum / period as f64;
        let stddev = moments.next(index).sqrt();
        upper[index] = middle_value + stddev * nb_dev_up;
        middle[index] = middle_value;
        lower[index] = middle_value - stddev * nb_dev_down;
        middle_sum -= input[index + 1 - period];
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variance_matches_population_variance_for_first_window() {
        let input = [1.0, 2.0, 3.0, 4.0, 5.0];
        let result = variance(&input, 5).unwrap();
        assert!(result[..4].iter().all(|value| value.is_nan()));
        assert_eq!(result[4], 2.0);
    }

    #[test]
    fn stddev_guards_talib_negative_zero_band() {
        let input = vec![42.0; 64];
        let result = stddev(&input, 20, 1.0).unwrap();
        assert!(result[..19].iter().all(|value| value.is_nan()));
        assert!(result[19..].iter().all(|value| *value == 0.0));
    }

    #[test]
    fn stddev_is_exact_sqrt_of_canonical_variance() {
        let input: Vec<f64> = (0..512)
            .map(|index| 100.0 + index as f64 * 0.01 + (index as f64 * 0.17).sin())
            .collect();
        let variance = variance(&input, 20).unwrap();
        let stddev = stddev(&input, 20, 1.0).unwrap();
        for index in 19..input.len() {
            let expected = variance[index].sqrt();
            assert_eq!(stddev[index], expected);
        }
    }

    #[test]
    fn stddev20_matches_generic_rolling_kernel() {
        let input: Vec<f64> = (0..256)
            .map(|index| 100.0 + index as f64 * 0.03 + (index as f64 * 0.07).sin())
            .collect();
        let mut specialized = vec![0.0; input.len()];
        let mut generic = vec![0.0; input.len()];
        stddev20_into(&input, &mut specialized).unwrap();
        stddev_rolling_into(&input, 20, 1.0, &mut generic).unwrap();
        for (index, (&actual, &expected)) in specialized.iter().zip(&generic).enumerate() {
            if index < 19 {
                assert!(actual.is_nan() && expected.is_nan());
            } else {
                assert!((actual - expected).abs() <= 1e-12, "index={index}");
            }
        }
    }

    #[test]
    fn stddev20_allocation_wrapper_matches_generic_and_preserves_warmup() {
        let input: Vec<f64> = (0..1024)
            .map(|index| 100.0 + index as f64 * 0.03 + (index as f64 * 0.07).sin())
            .collect();
        let specialized = stddev20(&input).unwrap();
        let generic = stddev(&input, 20, 1.0).unwrap();
        for (index, (&actual, &expected)) in specialized.iter().zip(&generic).enumerate() {
            if index < 19 {
                assert!(actual.is_nan() && expected.is_nan());
            } else {
                assert!((actual - expected).abs() <= 1e-12, "index={index}");
            }
        }

        let mut warm_input = input;
        warm_input[..4].fill(f64::NAN);
        let warm_actual = stddev20(&warm_input).unwrap();
        let warm_expected = stddev(&warm_input, 20, 1.0).unwrap();
        for (index, (&actual, &expected)) in warm_actual.iter().zip(&warm_expected).enumerate() {
            if expected.is_nan() {
                assert!(actual.is_nan(), "index={index}");
            } else {
                assert_eq!(actual, expected, "index={index}");
            }
        }
    }

    #[test]
    fn correlation_first_window_is_one_for_affine_series() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [9.0, 11.0, 13.0, 15.0, 17.0];
        let result = correlation(&x, &y, 5).unwrap();
        assert!(result[..4].iter().all(|value| value.is_nan()));
        assert!((result[4] - 1.0).abs() < 1.0e-15);

        let mut into_result = vec![0.0; x.len()];
        correlation_into(&x, &y, 5, &mut into_result).unwrap();
        for (actual, expected) in into_result.iter().zip(result) {
            if expected.is_nan() {
                assert!(actual.is_nan());
            } else {
                assert_eq!(*actual, expected);
            }
        }
    }

    #[test]
    fn bbands_middle_matches_talib_sma_sequence() {
        let input: Vec<f64> = (1..=128).map(|value| value as f64).collect();
        let (upper, middle, lower) = bbands_sma(&input, 20, 2.0, 2.0).unwrap();
        assert_eq!(upper.len(), input.len());
        assert_eq!(middle.len(), input.len());
        assert_eq!(lower.len(), input.len());
        assert!((middle[19] - 10.5).abs() < 1.0e-12);
        assert!((middle[127] - 118.5).abs() < 1.0e-12);
        assert!(upper[19] > middle[19]);
        assert!(lower[19] < middle[19]);
    }

    #[test]
    fn bands_and_variance_share_the_same_canonical_moments() {
        let input: Vec<f64> = (0..256)
            .map(|index| 50.0 + index as f64 * 0.02 + (index as f64 * 0.11).cos())
            .collect();
        let variance = variance(&input, 20).unwrap();
        let (upper, middle, lower) = bbands_sma(&input, 20, 2.0, 2.0).unwrap();
        for index in 19..input.len() {
            let sigma = variance[index].sqrt();
            assert_eq!(upper[index], middle[index] + 2.0 * sigma);
            assert_eq!(lower[index], middle[index] - 2.0 * sigma);
        }
    }

    #[test]
    fn upper_band_wrapper_matches_the_upper_projection_of_full_bands() {
        let input: Vec<f64> = (0..1024)
            .map(|index| 50.0 + index as f64 * 0.02 + (index as f64 * 0.11).cos())
            .collect();
        let upper = bbands_upper(&input, 20, 2.0).unwrap();
        let (expected, _, _) = bbands_sma(&input, 20, 2.0, 2.0).unwrap();
        for (index, (&actual, &expected)) in upper.iter().zip(&expected).enumerate() {
            if expected.is_nan() {
                assert!(actual.is_nan(), "index={index}");
            } else {
                assert_eq!(actual, expected, "index={index}");
            }
        }
    }

    #[test]
    fn variance20_matches_generic_rolling_variance() {
        let input: Vec<f64> = (0..256)
            .map(|index| 100.0 + index as f64 * 0.03 + (index as f64 * 0.07).sin())
            .collect();
        let expected = variance(&input, 20).unwrap();
        let actual = variance20(&input).unwrap();
        for (expected, actual) in expected.iter().zip(actual.iter()) {
            assert_eq!(expected.is_nan(), actual.is_nan());
            if expected.is_finite() {
                assert!((expected - actual).abs() <= 1e-9);
            }
        }
    }

    #[test]
    fn variance20_uses_exact_fallback_for_high_baseline_inputs() {
        let input: Vec<f64> = (0..256)
            .map(|index| 1.0e9 + index as f64 * 0.03 + (index as f64 * 0.07).sin())
            .collect();
        let expected = variance(&input, 20).unwrap();
        let actual = variance20(&input).unwrap();
        for (expected, actual) in expected.iter().zip(actual.iter()) {
            assert_eq!(expected.to_bits(), actual.to_bits());
        }
    }
}
