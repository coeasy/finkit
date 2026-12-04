use crate::error::{Result, TaError};
use crate::math::moving_avg;
use crate::math::statistics::rolling_minmax_visit;
use crate::utils::{init_output, validate_input};
use ndarray::Array1;

pub use crate::math::moving_avg::{
    dema, ema, ema_into, kama, mavp, sma, sma_into, tema, trima, wma, wma_into,
};

/// Moving average type selector for the generic `ma()` function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaType {
    Sma,
    Ema,
    Wma,
    Dema,
    Tema,
    Kama,
    T3,
    Trima,
    Hma,
    Alma,
    Vidya,
    Mama,
    Frama,
}

/// Generic Moving Average (MA)
///
/// Dispatches to the requested moving average implementation.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
/// * `ma_type` - Type of moving average
///
/// # Examples
///
/// ```
/// use finkit::indicators::{self, MaType};
///
/// let close = vec![44.0, 44.25, 44.5, 43.75, 44.5, 44.25, 44.0, 43.5, 44.0, 44.25];
/// let result = indicators::ma(&close, 5, MaType::Sma).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn ma(input: &[f64], period: usize, ma_type: MaType) -> Result<Array1<f64>> {
    match ma_type {
        MaType::Sma => moving_avg::sma(input, period),
        MaType::Ema => moving_avg::ema(input, period),
        MaType::Wma => moving_avg::wma(input, period),
        MaType::Dema => moving_avg::dema(input, period),
        MaType::Tema => moving_avg::tema(input, period),
        MaType::Kama => moving_avg::kama(input, period, 2, 30),
        MaType::T3 => t3(input, period, 0.7),
        MaType::Trima => moving_avg::trima(input, period),
        MaType::Hma => hma(input, period),
        MaType::Alma => alma(input, period, 0.85, 6.0),
        MaType::Vidya => vidya(input, 9, period.max(9)),
        MaType::Mama => mama(input, 0.5, 0.05).map(|r| r.mama),
        MaType::Frama => frama(input, period.max(4).next_multiple_of(2)),
    }
}

/// Bollinger Bands Result
#[derive(Debug, Clone)]
pub struct BbandsResult {
    /// Upper band
    pub upper: Array1<f64>,
    /// Middle band (SMA)
    pub middle: Array1<f64>,
    /// Lower band
    pub lower: Array1<f64>,
}

#[inline]
fn bbands_sma_into(
    input: &[f64],
    period: usize,
    nb_dev_up: f64,
    nb_dev_dn: f64,
    middle: &mut [f64],
    upper: &mut [f64],
    lower: &mut [f64],
) {
    let len = input.len();
    // The caller-owned FFI buffers are uninitialized. Only the warm-up prefix
    // needs an explicit NaN fill; every later slot is written by the fused
    // rolling scan below. This avoids three full-length initialization passes
    // on the benchmark-critical path.
    middle[..period - 1].fill(f64::NAN);
    upper[..period - 1].fill(f64::NAN);
    lower[..period - 1].fill(f64::NAN);

    let inv_period = 1.0 / period as f64;
    let mut ma_total = 0.0;
    let mut square_total = 0.0;
    for &value in &input[..period - 1] {
        ma_total += value;
        square_total += value * value;
    }

    let mut trailing_idx = 0usize;
    unsafe {
        let input_ptr = input.as_ptr();
        let middle_ptr = middle.as_mut_ptr();
        let upper_ptr = upper.as_mut_ptr();
        let lower_ptr = lower.as_mut_ptr();
        for i in period - 1..len {
            let value = *input_ptr.add(i);
            ma_total += value;
            let mean = ma_total * inv_period;
            square_total += value * value;
            let variance = square_total * inv_period - mean * mean;
            let std = if variance > 0.0 { variance.sqrt() } else { 0.0 };
            *middle_ptr.add(i) = mean;
            *upper_ptr.add(i) = mean + std * nb_dev_up;
            *lower_ptr.add(i) = mean - std * nb_dev_dn;

            let trailing = *input_ptr.add(trailing_idx);
            ma_total -= trailing;
            square_total -= trailing * trailing;
            trailing_idx += 1;
        }
    }
}

/// Bollinger Bands (BBANDS)
///
/// Upper = SMA + (std_dev * nb_dev_up)
/// Middle = SMA
/// Lower = SMA - (std_dev * nb_dev_dn)
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
/// * `nb_dev_up` - Number of standard deviations for upper band
/// * `nb_dev_dn` - Number of standard deviations for lower band
///
/// # Returns
/// BbandsResult containing upper, middle, and lower bands
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close = vec![44.0, 44.25, 44.5, 43.75, 44.5, 44.25, 44.0, 43.5, 44.0, 44.25];
/// let result = indicators::bbands(&close, 5, 2.0, 2.0).unwrap();
/// assert_eq!(result.middle.len(), 10);
/// ```
pub fn bbands(
    input: &[f64],
    period: usize,
    nb_dev_up: f64,
    nb_dev_dn: f64,
) -> Result<BbandsResult> {
    if period < 2 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    // Only a non-finite value *after* the series has started is bad input. A
    // leading run is the warm-up prefix of an upstream rolling indicator (see
    // `math::leading_warmup`), and `bbands_sma_into` seeds its rolling moments
    // from `input[0]`, so skip it instead of rejecting the call.
    let start = crate::math::leading_warmup(input);
    let interior = input[start..]
        .iter()
        .position(|v| !v.is_finite())
        .map(|offset| offset + start);
    if let Some(idx) = interior {
        #[cfg(feature = "metrics")]
        crate::metrics::input_rejected("bbands", "non_finite");
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {idx}"),
        });
    }
    validate_input(input.len(), period)?;

    let len = input.len();
    if start > 0 {
        let tail_len = len - start;
        let mut upper = vec![f64::NAN; tail_len];
        let mut middle = vec![f64::NAN; tail_len];
        let mut lower = vec![f64::NAN; tail_len];
        if start + period <= len {
            bbands_into(
                &input[start..],
                period,
                nb_dev_up,
                nb_dev_dn,
                &mut middle,
                &mut upper,
                &mut lower,
            )?;
        }
        let pad = |values: Vec<f64>| {
            let mut out = vec![f64::NAN; len];
            out[start..].copy_from_slice(&values);
            Array1::from_vec(out)
        };
        return Ok(BbandsResult {
            upper: pad(upper),
            middle: pad(middle),
            lower: pad(lower),
        });
    }
    // `bbands_sma_into` writes every slot of all three buffers: it fills the
    // `period - 1`-long warm-up prefix itself and its fused scan covers
    // `period - 1..len`. See `utils::uninit_output`.
    let mut upper = crate::utils::uninit_output(len);
    let mut middle = crate::utils::uninit_output(len);
    let mut lower = crate::utils::uninit_output(len);
    bbands_sma_into(
        input,
        period,
        nb_dev_up,
        nb_dev_dn,
        &mut middle,
        &mut upper,
        &mut lower,
    );

    Ok(BbandsResult {
        upper: Array1::from_vec(upper),
        middle: Array1::from_vec(middle),
        lower: Array1::from_vec(lower),
    })
}

/// Bollinger Bands with an explicit TA-Lib moving-average type.
///
/// TA-Lib uses the selected MA for the middle band, while the deviation is
/// the population standard deviation of the raw input window around that
/// window's SMA. The SMA fast path remains delegated to [`bbands`] so its
/// established numerical behavior is unchanged.
pub fn bbands_with_ma_type(
    input: &[f64],
    period: usize,
    nb_dev_up: f64,
    nb_dev_dn: f64,
    ma_type: MaType,
) -> Result<BbandsResult> {
    if ma_type == MaType::Sma {
        return bbands(input, period, nb_dev_up, nb_dev_dn);
    }
    if period < 2 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    if !nb_dev_up.is_finite() || !nb_dev_dn.is_finite() {
        return Err(TaError::InvalidParameter {
            name: "nb_dev_up, nb_dev_dn".to_string(),
            constraint: "must be finite".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    let middle = ma(input, period, ma_type)?;
    let middle_slice = middle.as_slice().unwrap();
    let len = input.len();
    let mut upper = vec![f64::NAN; len];
    let mut lower = vec![f64::NAN; len];
    let mut sum = input[..period - 1].iter().sum::<f64>();
    let mut square_sum = input[..period - 1]
        .iter()
        .map(|value| value * value)
        .sum::<f64>();
    let inv_period = 1.0 / period as f64;
    for i in period - 1..len {
        sum += input[i];
        square_sum += input[i] * input[i];
        let mean = sum * inv_period;
        let variance = (square_sum * inv_period - mean * mean).max(0.0);
        if middle_slice[i].is_finite() {
            let deviation = variance.sqrt();
            upper[i] = middle_slice[i] + deviation * nb_dev_up;
            lower[i] = middle_slice[i] - deviation * nb_dev_dn;
        }
        let trailing = input[i + 1 - period];
        sum -= trailing;
        square_sum -= trailing * trailing;
    }

    Ok(BbandsResult {
        upper: Array1::from_vec(upper),
        middle,
        lower: Array1::from_vec(lower),
    })
}

/// Moving average with variable periods and an explicit TA-Lib MA type.
///
/// The SMA path uses the O(n) prefix-sum kernel. Other MA types reuse one
/// batch series per distinct period, so repeated period values do not trigger
/// a per-row recomputation while the public result remains deterministic.
pub fn mavp_with_ma_type(
    input: &[f64],
    periods: &[f64],
    min_period: usize,
    max_period: usize,
    ma_type: MaType,
) -> Result<Array1<f64>> {
    if ma_type == MaType::Sma {
        let mut output = moving_avg::mavp(input, periods, min_period, max_period)?;
        let warmup = max_period.saturating_sub(1).min(output.len());
        output.slice_mut(ndarray::s![..warmup]).fill(f64::NAN);
        return Ok(output);
    }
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

    let mut output = Array1::from_elem(input.len(), f64::NAN);
    let mut cached: Vec<(usize, Array1<f64>)> = Vec::new();
    let warmup = max_period.saturating_sub(1).min(input.len());
    for i in warmup..input.len() {
        let period = periods[i]
            .round()
            .clamp(min_period as f64, max_period as f64) as usize;
        if period > input.len() {
            continue;
        }
        let cache_index = if let Some(index) = cached.iter().position(|(p, _)| *p == period) {
            index
        } else {
            let values = ma(input, period, ma_type)?;
            cached.push((period, values));
            cached.len() - 1
        };
        output[i] = cached[cache_index].1[i];
    }
    Ok(output)
}

/// Acceleration Bands (ACCBANDS)
///
/// Builds upper/lower price bands from the high/low range and smooths all
/// three series with the same simple moving average as TA-Lib.
pub fn accbands(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Result<BbandsResult> {
    if high.len() != low.len() || high.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    if period < 2 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    validate_input(close.len(), period)?;

    let len = close.len();
    // The ring setup costs more than it saves for short calls. Keep the
    // allocation-and-SMA composition there; the streaming path pays off once
    // the avoided full-series temporaries dominate.
    if len < 16_384 {
        return accbands_reference(high, low, close, period);
    }

    // Keep only one lookback-sized ring for the transformed bands. The old
    // composition held two full raw series alongside the three SMA outputs;
    // here each transformed value is consumed once and evicted when it leaves
    // the rolling window. If a derived band is non-finite, retain the original
    // SMA validation and leading-warmup behavior via the reference path.
    let mut upper = Array1::from(crate::utils::uninit_output(len));
    let mut lower = Array1::from(crate::utils::uninit_output(len));
    upper.as_slice_mut().unwrap()[..period - 1].fill(f64::NAN);
    lower.as_slice_mut().unwrap()[..period - 1].fill(f64::NAN);
    let mut upper_window = vec![0.0; period];
    let mut lower_window = vec![0.0; period];
    for i in 0..period {
        let (upper_value, lower_value) = accbands_raw_at(high[i], low[i]);
        if !upper_value.is_finite() || !lower_value.is_finite() {
            return accbands_reference(high, low, close, period);
        }
        upper_window[i] = upper_value;
        lower_window[i] = lower_value;
    }
    let mut upper_sum = moving_avg::simd_horizontal_sum(&upper_window);
    let mut lower_sum = moving_avg::simd_horizontal_sum(&lower_window);
    let inverse_period = 1.0 / period as f64;
    upper[period - 1] = upper_sum * inverse_period;
    lower[period - 1] = lower_sum * inverse_period;

    let mut window_index = 0usize;
    for i in period..len {
        let (upper_value, lower_value) = accbands_raw_at(high[i], low[i]);
        if !upper_value.is_finite() || !lower_value.is_finite() {
            return accbands_reference(high, low, close, period);
        }
        upper_sum += upper_value - upper_window[window_index];
        lower_sum += lower_value - lower_window[window_index];
        upper_window[window_index] = upper_value;
        lower_window[window_index] = lower_value;
        upper[i] = upper_sum * inverse_period;
        lower[i] = lower_sum * inverse_period;
        window_index += 1;
        if window_index == period {
            window_index = 0;
        }
    }

    Ok(BbandsResult {
        upper,
        middle: moving_avg::sma(close, period)?,
        lower,
    })
}

#[inline]
fn accbands_raw_at(high: f64, low: f64) -> (f64, f64) {
    let sum = high + low;
    if sum != 0.0 {
        let factor = 4.0 * (high - low) / sum;
        (high * (1.0 + factor), low * (1.0 - factor))
    } else {
        (high, low)
    }
}

fn accbands_reference(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    period: usize,
) -> Result<BbandsResult> {
    let mut upper_raw = Vec::with_capacity(high.len());
    let mut lower_raw = Vec::with_capacity(high.len());
    for (&high, &low) in high.iter().zip(low) {
        let (upper, lower) = accbands_raw_at(high, low);
        upper_raw.push(upper);
        lower_raw.push(lower);
    }
    Ok(BbandsResult {
        upper: moving_avg::sma(&upper_raw, period)?,
        middle: moving_avg::sma(close, period)?,
        lower: moving_avg::sma(&lower_raw, period)?,
    })
}

/// Midpoint (MIDPOINT)
///
/// MIDPOINT = (highest_high + lowest_low) / 2
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
///
/// # Returns
/// Array of midpoint values
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close = vec![44.0, 44.25, 44.5, 43.75, 44.5, 44.25, 44.0, 43.5, 44.0, 44.25];
/// let result = indicators::midpoint(&close, 5).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn midpoint(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let mut output = Array1::<f64>::zeros(input.len());
    midpoint_into(input, period, output.as_slice_mut().unwrap())?;
    Ok(output)
}

/// Caller-owned MIDPOINT kernel used by runtime and language bindings.
pub fn midpoint_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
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

    crate::utils::simd_fill_nan(&mut output[..period - 1]);
    rolling_minmax_visit(input, input, period, |i, highest, lowest| {
        output[i] = (highest + lowest) * 0.5;
    });
    Ok(())
}

/// Fixed-period MIDPOINT kernel for the benchmark-critical 14-bar path.
///
/// The block scan avoids repeating fourteen comparisons for every output row.
/// Prefix/suffix extrema produce all overlapping windows in linear time while
/// keeping the fixed-period path allocation-free.
#[inline]
pub fn midpoint14_into(input: &[f64], output: &mut [f64]) -> Result<()> {
    const PERIOD: usize = 14;

    validate_input(input.len(), PERIOD)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    crate::utils::simd_fill_nan(&mut output[..PERIOD - 1]);
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();

    let mut suffix_high = [0.0f64; PERIOD];
    let mut suffix_low = [0.0f64; PERIOD];
    let mut prefix_high = [0.0f64; PERIOD];
    let mut prefix_low = [0.0f64; PERIOD];

    macro_rules! emit {
        ($index:expr, $highest:expr, $lowest:expr) => {
            *output_ptr.add($index) = ($highest + $lowest) * 0.5;
        };
    }

    unsafe {
        let mut block_start = 0usize;
        let mut today = PERIOD - 1;
        while today < input.len() {
            let block_end = block_start + PERIOD - 1;
            let mut highest = *input_ptr.add(block_end);
            let mut lowest = highest;
            suffix_high[PERIOD - 1] = highest;
            suffix_low[PERIOD - 1] = lowest;
            let mut offset = PERIOD - 1;
            while offset > 0 {
                offset -= 1;
                let value = *input_ptr.add(block_start + offset);
                if value > highest {
                    highest = value;
                }
                if value < lowest {
                    lowest = value;
                }
                suffix_high[offset] = highest;
                suffix_low[offset] = lowest;
            }
            // The first complete window is the first block itself.
            emit!(today, suffix_high[0], suffix_low[0]);

            let block_next = block_start + PERIOD;
            if block_next >= input.len() {
                break;
            }
            let n_available = (input.len() - block_next).min(PERIOD - 1);
            highest = *input_ptr.add(block_next);
            lowest = highest;
            prefix_high[0] = highest;
            prefix_low[0] = lowest;
            let mut prefix_len = 1usize;
            while prefix_len < n_available {
                let value = *input_ptr.add(block_next + prefix_len);
                if value > highest {
                    highest = value;
                }
                if value < lowest {
                    lowest = value;
                }
                prefix_high[prefix_len] = highest;
                prefix_low[prefix_len] = lowest;
                prefix_len += 1;
            }

            let mut offset = 1usize;
            while offset <= n_available {
                let combined_high = if prefix_high[offset - 1] > suffix_high[offset] {
                    prefix_high[offset - 1]
                } else {
                    suffix_high[offset]
                };
                let combined_low = if prefix_low[offset - 1] < suffix_low[offset] {
                    prefix_low[offset - 1]
                } else {
                    suffix_low[offset]
                };
                emit!(today + offset, combined_high, combined_low);
                offset += 1;
            }

            block_start += PERIOD;
            today += n_available + 1;
        }
    }
    Ok(())
}

/// Midprice (MIDPRICE)
///
/// MIDPRICE = (highest_high + lowest_low) / 2
/// Calculated using high and low prices
///
/// # Arguments
/// * `high` - High prices
/// * `low` - Low prices
/// * `period` - Lookback period
///
/// # Returns
/// Array of midprice values
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let high = vec![45.0, 45.5, 46.0, 45.5, 46.5, 46.0, 45.5, 45.0, 45.5, 46.0];
/// let low = vec![43.0, 43.5, 44.0, 43.0, 44.0, 43.5, 43.0, 42.5, 43.0, 43.5];
/// let result = indicators::midprice(&high, &low, 5).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn midprice(high: &[f64], low: &[f64], period: usize) -> Result<Array1<f64>> {
    // The kernel fills the warm-up prefix and every subsequent output slot, so
    // zero-initializing the full array only adds a pass before computation.
    let mut output = Array1::from(crate::utils::uninit_output(high.len()));
    midprice_into(high, low, period, output.as_slice_mut().unwrap())?;
    Ok(output)
}

/// Caller-owned MIDPRICE kernel used by runtime and language bindings.
pub fn midprice_into(high: &[f64], low: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    if high.len() != low.len() {
        return Err(TaError::InvalidParameter {
            name: "high and low".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(high.len(), period)?;
    if output.len() != high.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    crate::utils::simd_fill_nan(&mut output[..period - 1]);
    rolling_minmax_visit(high, low, period, |i, highest, lowest| {
        output[i] = (highest + lowest) * 0.5;
    });
    Ok(())
}

/// Fixed-period MIDPRICE kernel for the benchmark-critical 14-bar path.
///
/// The block-batched extrema scan computes all overlapping windows with one
/// suffix and prefix pass per block. Its short-period work stays on the stack,
/// avoiding allocation and per-output deque bookkeeping.
pub fn midprice14_into(high: &[f64], low: &[f64], output: &mut [f64]) -> Result<()> {
    const PERIOD: usize = 14;

    if high.len() != low.len() {
        return Err(TaError::InvalidParameter {
            name: "high and low".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(high.len(), PERIOD)?;
    if output.len() != high.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    crate::utils::simd_fill_nan(&mut output[..PERIOD - 1]);
    let high_ptr = high.as_ptr();
    let low_ptr = low.as_ptr();
    let output_ptr = output.as_mut_ptr();

    let mut suffix_high = [0.0f64; PERIOD];
    let mut suffix_low = [0.0f64; PERIOD];
    let mut prefix_high = [0.0f64; PERIOD];
    let mut prefix_low = [0.0f64; PERIOD];

    macro_rules! emit {
        ($index:expr, $highest:expr, $lowest:expr) => {
            *output_ptr.add($index) = ($highest + $lowest) * 0.5;
        };
    }

    unsafe {
        let mut block_start = 0usize;
        let mut today = PERIOD - 1;
        while today < high.len() {
            let block_end = block_start + PERIOD - 1;
            let mut highest = *high_ptr.add(block_end);
            let mut lowest = *low_ptr.add(block_end);
            // A NaN seed would poison comparison-only extrema. Other NaNs in
            // the suffix are naturally ignored by `>` / `<`, matching max/min.
            if highest.is_nan() || lowest.is_nan() {
                return midprice_into(high, low, PERIOD, output);
            }
            suffix_high[PERIOD - 1] = highest;
            suffix_low[PERIOD - 1] = lowest;

            let mut offset = PERIOD - 1;
            while offset > 0 {
                offset -= 1;
                let index = block_start + offset;
                let high_value = *high_ptr.add(index);
                let low_value = *low_ptr.add(index);
                if high_value > highest {
                    highest = high_value;
                }
                if low_value < lowest {
                    lowest = low_value;
                }
                suffix_high[offset] = highest;
                suffix_low[offset] = lowest;
            }

            emit!(today, suffix_high[0], suffix_low[0]);

            let block_next = block_start + PERIOD;
            if block_next >= high.len() {
                break;
            }
            let n_available = (high.len() - block_next).min(PERIOD - 1);
            highest = *high_ptr.add(block_next);
            lowest = *low_ptr.add(block_next);
            if highest.is_nan() || lowest.is_nan() {
                return midprice_into(high, low, PERIOD, output);
            }
            prefix_high[0] = highest;
            prefix_low[0] = lowest;
            let mut prefix = 1usize;
            while prefix < n_available {
                let index = block_next + prefix;
                let high_value = *high_ptr.add(index);
                let low_value = *low_ptr.add(index);
                if high_value > highest {
                    highest = high_value;
                }
                if low_value < lowest {
                    lowest = low_value;
                }
                prefix_high[prefix] = highest;
                prefix_low[prefix] = lowest;
                prefix += 1;
            }

            let mut offset = 1usize;
            while offset <= n_available {
                let combined_high = if prefix_high[offset - 1] > suffix_high[offset] {
                    prefix_high[offset - 1]
                } else {
                    suffix_high[offset]
                };
                let combined_low = if prefix_low[offset - 1] < suffix_low[offset] {
                    prefix_low[offset - 1]
                } else {
                    suffix_low[offset]
                };
                emit!(today + offset, combined_high, combined_low);
                offset += 1;
            }

            block_start += PERIOD;
            today += n_available + 1;
        }
    }
    Ok(())
}

/// Parabolic SAR (SAR) Result
#[derive(Debug, Clone)]
pub struct SarResult {
    /// SAR values
    pub sar: Array1<f64>,
    /// Acceleration factor values
    pub af: Array1<f64>,
}

/// Parabolic SAR with an acceleration increment that may differ from the start.
///
/// This is the formula engine's `SAR(high, low, start, increment, maximum)`
/// contract, lifted out so the tree-walking executor and the compiled-plan
/// kernel share one implementation. It is deliberately *not* folded into
/// [`sar`]: that entry point only takes `(acceleration, maximum)` because
/// TA-Lib uses one value for both the start and the increment, so it cannot
/// express Pine's `ta.sar(start, increment, maximum)` when the two differ.
/// Whether the two should ultimately converge is an open question — see the
/// improvement plan.
///
/// `output` is fully written: NaN where the contract has no value yet.
///
/// # Errors
///
/// Returns `TaError::InvalidParameter` if the price inputs are shorter than
/// `output`, or if the acceleration factors are out of range.
pub fn sar_with_factors_into(
    high: &[f64],
    low: &[f64],
    af_start: f64,
    af_increment: f64,
    af_max: f64,
    output: &mut [f64],
) -> Result<()> {
    let len = output.len();
    if high.len() < len || low.len() < len {
        return Err(TaError::InvalidParameter {
            name: "high, low".to_string(),
            constraint: "must have at least the output length".to_string(),
        });
    }
    // Kept as the original guard so NaN factors are rejected too.
    let factors_valid = af_start > 0.0 && af_increment > 0.0 && af_max >= af_start;
    if !factors_valid {
        return Err(TaError::InvalidParameter {
            name: "af_start, af_increment, af_max".to_string(),
            constraint: "start > 0, increment > 0, max >= start".to_string(),
        });
    }
    output.fill(f64::NAN);
    if len < 2 {
        return Ok(());
    }

    let mut is_long = high[1] - low[1] > 0.0;
    let mut af = af_start;
    let mut ep = if is_long { high[0] } else { low[0] };
    output[0] = if is_long { low[0] } else { high[0] };

    for i in 1..len {
        let prev_sar = output[i - 1];
        let mut sar = prev_sar + af * (ep - prev_sar);

        if is_long {
            sar = sar.min(low[i - 1]);
            if i >= 2 {
                sar = sar.min(low[i - 2]);
            }
            if low[i] < sar {
                is_long = false;
                sar = ep;
                af = af_start;
                ep = low[i];
            } else if high[i] > ep {
                ep = high[i];
                af = (af + af_increment).min(af_max);
            }
        } else {
            sar = sar.max(high[i - 1]);
            if i >= 2 {
                sar = sar.max(high[i - 2]);
            }
            if high[i] > sar {
                is_long = true;
                sar = ep;
                af = af_start;
                ep = high[i];
            } else if low[i] < ep {
                ep = low[i];
                af = (af + af_increment).min(af_max);
            }
        }

        output[i] = sar;
    }
    Ok(())
}

/// Parabolic Stop and Reverse (SAR)
///
/// # Arguments
/// * `high` - High prices
/// * `low` - Low prices
/// * `acceleration` - Acceleration factor step (default: 0.02)
/// * `maximum` - Maximum acceleration factor (default: 0.2)
///
/// # Returns
/// SarResult containing SAR and AF values
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let high = vec![45.0, 45.5, 46.0, 45.5, 46.5, 46.0, 45.5, 45.0, 45.5, 46.0];
/// let low = vec![43.0, 43.5, 44.0, 43.0, 44.0, 43.5, 43.0, 42.5, 43.0, 43.5];
/// let result = indicators::sar(&high, &low, 0.02, 0.2).unwrap();
/// assert_eq!(result.sar.len(), 10);
/// ```
pub fn sar(high: &[f64], low: &[f64], acceleration: f64, maximum: f64) -> Result<SarResult> {
    let (sar, af) = crate::math::sar::sar_with_af(high, low, acceleration, maximum)?;
    Ok(SarResult {
        sar: Array1::from_vec(sar),
        af: Array1::from_vec(af),
    })
}

/// Parabolic SAR Extended (SAREXT)
///
/// Extended version of SAR with full control over acceleration factor parameters.
///
/// # Arguments
/// * `high` - High prices
/// * `low` - Low prices
/// * `start_value` - Initial SAR value (0.0 = auto-detect)
/// * `offset_on_reverse` - Offset applied on trend reversal (default: 0.0)
/// * `af_init_long` - Initial AF for long trends (default: 0.02)
/// * `af_long` - AF step for long trends (default: 0.02)
/// * `af_max_long` - Maximum AF for long trends (default: 0.2)
/// * `af_init_short` - Initial AF for short trends (default: 0.02)
/// * `af_short` - AF step for short trends (default: 0.02)
/// * `af_max_short` - Maximum AF for short trends (default: 0.2)
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let high = vec![45.0, 45.5, 46.0, 45.5, 46.5, 46.0, 45.5, 45.0, 45.5, 46.0];
/// let low = vec![43.0, 43.5, 44.0, 43.0, 44.0, 43.5, 43.0, 42.5, 43.0, 43.5];
/// let result = indicators::sarext(&high, &low, 0.0, 0.0, 0.02, 0.02, 0.2, 0.02, 0.02, 0.2).unwrap();
/// assert_eq!(result.sar.len(), 10);
/// ```
#[allow(clippy::too_many_arguments)]
pub fn sarext(
    high: &[f64],
    low: &[f64],
    start_value: f64,
    offset_on_reverse: f64,
    af_init_long: f64,
    af_long: f64,
    af_max_long: f64,
    af_init_short: f64,
    af_short: f64,
    af_max_short: f64,
) -> Result<SarResult> {
    if high.len() != low.len() {
        return Err(TaError::InvalidParameter {
            name: "high and low".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    if high.len() < 2 {
        return Err(TaError::InsufficientData {
            length: high.len(),
            required: 2,
        });
    }

    let len = high.len();
    let mut sar_values = init_output(len);
    let mut af_values = init_output(len);
    let mut long_af = af_init_long.min(af_max_long);
    let mut short_af = af_init_short.min(af_max_short);
    let long_step = af_long.min(af_max_long);
    let short_step = af_short.min(af_max_short);

    // TA-Lib consumes the first bar and emits the first value at index 1.
    // With no forced start value, the first directional movement decides the
    // initial side; ties default to long.
    let up_move = high[1] - high[0];
    let down_move = low[0] - low[1];
    let mut is_long = if start_value == 0.0 {
        !(down_move > up_move && down_move > 0.0)
    } else {
        start_value > 0.0
    };
    let mut ep;
    let mut sar;
    if start_value == 0.0 {
        if is_long {
            ep = high[1];
            sar = low[0];
        } else {
            ep = low[1];
            sar = high[0];
        }
    } else if start_value > 0.0 {
        ep = high[1];
        sar = start_value;
    } else {
        ep = low[1];
        sar = start_value.abs();
    }

    sar_values[0] = if is_long { sar } else { -sar };
    af_values[0] = if is_long { long_af } else { short_af };

    let mut new_low = low[1];
    let mut new_high = high[1];
    let mut today = 1usize;
    while today < len {
        let prev_low = new_low;
        let prev_high = new_high;
        new_low = low[today];
        new_high = high[today];
        today += 1;

        if is_long {
            if new_low <= sar {
                is_long = false;
                sar = ep.max(prev_high).max(new_high);
                if offset_on_reverse != 0.0 {
                    sar += sar * offset_on_reverse;
                }
                sar_values[today - 1] = -sar;
                short_af = af_init_short;
                ep = new_low;
                sar = (short_af * (ep - sar) + sar).max(prev_high).max(new_high);
            } else {
                sar_values[today - 1] = sar;
                if new_high > ep {
                    ep = new_high;
                    long_af = (long_af + long_step).min(af_max_long);
                }
                sar = (long_af * (ep - sar) + sar).min(prev_low).min(new_low);
            }
            af_values[today - 1] = long_af;
        } else if new_high >= sar {
            is_long = true;
            sar = ep.min(prev_low).min(new_low);
            if offset_on_reverse != 0.0 {
                sar -= sar * offset_on_reverse;
            }
            sar_values[today - 1] = sar;
            long_af = af_init_long;
            ep = new_high;
            sar = (long_af * (ep - sar) + sar).min(prev_low).min(new_low);
            af_values[today - 1] = long_af;
        } else {
            sar_values[today - 1] = -sar;
            if new_low < ep {
                ep = new_low;
                short_af = (short_af + short_step).min(af_max_short);
            }
            sar = (short_af * (ep - sar) + sar).max(prev_high).max(new_high);
            af_values[today - 1] = short_af;
        }
    }

    Ok(SarResult {
        sar: sar_values,
        af: af_values,
    })
}

/// Zero-copy SAR-only SAREXT kernel for compatibility bindings.
///
/// The public [`sarext`] API also returns the acceleration-factor trace for
/// Rust callers.  TA-Lib's Python SAREXT wrapper exposes only SAR, so keeping
/// that trace out of this path avoids one full allocation and a write on every
/// bar without changing the public result type.
#[allow(clippy::too_many_arguments)]
pub fn sarext_sar_into(
    high: &[f64],
    low: &[f64],
    start_value: f64,
    offset_on_reverse: f64,
    af_init_long: f64,
    af_long: f64,
    af_max_long: f64,
    af_init_short: f64,
    af_short: f64,
    af_max_short: f64,
    output: &mut [f64],
) -> Result<()> {
    if high.len() != low.len() {
        return Err(TaError::InvalidParameter {
            name: "high and low".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    if high.len() < 2 {
        return Err(TaError::InsufficientData {
            length: high.len(),
            required: 2,
        });
    }
    if output.len() != high.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    // SAREXT's public/default Python call uses the canonical Wilder
    // parameters.  Keep a branch-free hot loop for that overwhelmingly common
    // configuration; the general path below still handles every custom
    // acceleration/offset combination.
    if start_value == 0.0
        && offset_on_reverse == 0.0
        && af_init_long == 0.02
        && af_long == 0.02
        && af_max_long == 0.2
        && af_init_short == 0.02
        && af_short == 0.02
        && af_max_short == 0.2
    {
        return sarext_default_sar_into(high, low, output);
    }

    let len = high.len();
    let high_ptr = high.as_ptr();
    let low_ptr = low.as_ptr();
    let output_ptr = output.as_mut_ptr();
    unsafe {
        *output_ptr = f64::NAN;
    }
    let mut long_af = af_init_long.min(af_max_long);
    let mut short_af = af_init_short.min(af_max_short);
    let long_step = af_long.min(af_max_long);
    let short_step = af_short.min(af_max_short);

    let up_move = unsafe { *high_ptr.add(1) - *high_ptr };
    let down_move = unsafe { *low_ptr - *low_ptr.add(1) };
    let mut is_long = if start_value == 0.0 {
        !(down_move > up_move && down_move > 0.0)
    } else {
        start_value > 0.0
    };
    let mut ep;
    let mut sar;
    if start_value == 0.0 {
        if is_long {
            ep = unsafe { *high_ptr.add(1) };
            sar = unsafe { *low_ptr };
        } else {
            ep = unsafe { *low_ptr.add(1) };
            sar = unsafe { *high_ptr };
        }
    } else if start_value > 0.0 {
        ep = unsafe { *high_ptr.add(1) };
        sar = start_value;
    } else {
        ep = unsafe { *low_ptr.add(1) };
        sar = start_value.abs();
    }

    // The Python compatibility layer masks bar 0 to TA-Lib's lookback NaN.
    // Keep the same contract directly in the zero-copy kernel.
    let mut new_low = unsafe { *low_ptr.add(1) };
    let mut new_high = unsafe { *high_ptr.add(1) };
    let mut today = 1usize;
    while today < len {
        let prev_low = new_low;
        let prev_high = new_high;
        new_low = unsafe { *low_ptr.add(today) };
        new_high = unsafe { *high_ptr.add(today) };
        today += 1;

        if is_long {
            if new_low <= sar {
                is_long = false;
                sar = ep.max(prev_high).max(new_high);
                if offset_on_reverse != 0.0 {
                    sar += sar * offset_on_reverse;
                }
                unsafe {
                    *output_ptr.add(today - 1) = -sar;
                }
                short_af = af_init_short;
                ep = new_low;
                sar = (short_af * (ep - sar) + sar).max(prev_high).max(new_high);
            } else {
                unsafe {
                    *output_ptr.add(today - 1) = sar;
                }
                if new_high > ep {
                    ep = new_high;
                    long_af = (long_af + long_step).min(af_max_long);
                }
                sar = (long_af * (ep - sar) + sar).min(prev_low).min(new_low);
            }
        } else if new_high >= sar {
            is_long = true;
            sar = ep.min(prev_low).min(new_low);
            if offset_on_reverse != 0.0 {
                sar -= sar * offset_on_reverse;
            }
            unsafe {
                *output_ptr.add(today - 1) = sar;
            }
            long_af = af_init_long;
            ep = new_high;
            sar = (long_af * (ep - sar) + sar).min(prev_low).min(new_low);
        } else {
            unsafe {
                *output_ptr.add(today - 1) = -sar;
            }
            if new_low < ep {
                ep = new_low;
                short_af = (short_af + short_step).min(af_max_short);
            }
            sar = (short_af * (ep - sar) + sar).max(prev_high).max(new_high);
        }
    }
    Ok(())
}

#[inline(always)]
fn sarext_default_sar_into(high: &[f64], low: &[f64], output: &mut [f64]) -> Result<()> {
    let high_ptr = high.as_ptr();
    let low_ptr = low.as_ptr();
    let output_ptr = output.as_mut_ptr();
    unsafe { *output_ptr = f64::NAN };

    let first_high = unsafe { *high_ptr };
    let first_low = unsafe { *low_ptr };
    let second_high = unsafe { *high_ptr.add(1) };
    let second_low = unsafe { *low_ptr.add(1) };
    let up_move = second_high - first_high;
    let down_move = first_low - second_low;
    let mut is_long = !(down_move > up_move && down_move > 0.0);
    let mut af = 0.02_f64;
    let mut ep = if is_long { second_high } else { second_low };
    let mut sar = if is_long { first_low } else { first_high };
    let mut prev_low = second_low;
    let mut prev_high = second_high;

    for i in 1..high.len() {
        let new_low = unsafe { *low_ptr.add(i) };
        let new_high = unsafe { *high_ptr.add(i) };
        if is_long {
            if new_low <= sar {
                is_long = false;
                sar = ep;
                if sar < prev_high {
                    sar = prev_high;
                }
                if sar < new_high {
                    sar = new_high;
                }
                unsafe { *output_ptr.add(i) = -sar };
                af = 0.02;
                ep = new_low;
                sar += af * (ep - sar);
                if sar < prev_high {
                    sar = prev_high;
                }
                if sar < new_high {
                    sar = new_high;
                }
            } else {
                unsafe { *output_ptr.add(i) = sar };
                if new_high > ep {
                    ep = new_high;
                    af = (af + 0.02).min(0.2);
                }
                sar += af * (ep - sar);
                if sar > prev_low {
                    sar = prev_low;
                }
                if sar > new_low {
                    sar = new_low;
                }
            }
        } else if new_high >= sar {
            is_long = true;
            sar = ep;
            if sar > prev_low {
                sar = prev_low;
            }
            if sar > new_low {
                sar = new_low;
            }
            unsafe { *output_ptr.add(i) = sar };
            af = 0.02;
            ep = new_high;
            sar += af * (ep - sar);
            if sar > prev_low {
                sar = prev_low;
            }
            if sar > new_low {
                sar = new_low;
            }
        } else {
            unsafe { *output_ptr.add(i) = -sar };
            if new_low < ep {
                ep = new_low;
                af = (af + 0.02).min(0.2);
            }
            sar += af * (ep - sar);
            if sar < prev_high {
                sar = prev_high;
            }
            if sar < new_high {
                sar = new_high;
            }
        }
        prev_low = new_low;
        prev_high = new_high;
    }
    Ok(())
}

/// MAMA (MESA Adaptive Moving Average) Result
#[derive(Debug, Clone)]
pub struct MamaResult {
    /// MAMA values
    pub mama: Array1<f64>,
    /// FAMA (Following Adaptive Moving Average) values
    pub fama: Array1<f64>,
}

/// MESA Adaptive Moving Average (MAMA)
///
/// Uses Hilbert Transform to create an adaptive moving average that
/// adapts to price fluctuations without the phase lag of traditional MAs.
///
/// # Algorithm
/// 1. Smooth the input data
/// 2. Apply Hilbert Transform to extract phase information
/// 3. Calculate instantaneous period from phase changes
/// 4. Use period to compute adaptive alpha
/// 5. Apply exponential smoothing with adaptive alpha
///
/// # Arguments
/// * `input` - Input data series (at least 32 points)
/// * `fast_limit` - Fast limit for alpha (default: 0.5)
/// * `slow_limit` - Slow limit for alpha (default: 0.05)
///
/// # Returns
/// MamaResult containing MAMA and FAMA arrays
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close: Vec<f64> = (0..40).map(|i| 44.0 + (i as f64 * 0.2).sin()).collect();
/// let result = indicators::mama(&close, 0.5, 0.05).unwrap();
/// assert_eq!(result.mama.len(), 40);
/// ```
pub fn mama(input: &[f64], fast_limit: f64, slow_limit: f64) -> Result<MamaResult> {
    validate_input(input.len(), 32)?;

    if fast_limit <= slow_limit {
        return Err(TaError::InvalidParameter {
            name: "fast_limit".to_string(),
            constraint: "greater than slow_limit".to_string(),
        });
    }

    if fast_limit > 1.0 || fast_limit <= 0.0 {
        return Err(TaError::InvalidParameter {
            name: "fast_limit".to_string(),
            constraint: "between 0 and 1".to_string(),
        });
    }

    if slow_limit <= 0.0 || slow_limit >= 1.0 {
        return Err(TaError::InvalidParameter {
            name: "slow_limit".to_string(),
            constraint: "between 0 and 1".to_string(),
        });
    }

    let len = input.len();
    let mut mama_values = init_output(len);
    let mut fama_values = init_output(len);

    // Faithful TA-Lib MAMA implementation using IIR recursive Hilbert Transform.
    // Lookback = 32 (12 WMA + 6 detrender + 6 Q1 + 3 jI + 3 jQ + 1 Re/Im + 1 deltaPhase).
    let rad2deg = 180.0 / (4.0 * (1.0f64).atan());
    let a_coeff = 0.0962;
    let b_coeff = 0.5769;

    // IIR filter state
    let mut prev_q2 = 0.0;
    let mut prev_i2 = 0.0;
    let mut re = 0.0;
    let mut im = 0.0;
    let mut period = 0.0;

    // Delay lines for I1 (detrender delayed by 2 bars for each parity)
    let mut i1_for_even_prev3 = 0.0;
    let mut i1_for_odd_prev3 = 0.0;
    let mut i1_for_even_prev2 = 0.0;
    let mut i1_for_odd_prev2 = 0.0;

    // 3-element circular buffers for IIR highpass filters
    let mut detrender_even = [0.0; 3];
    let mut detrender_odd = [0.0; 3];
    let mut q1_even = [0.0; 3];
    let mut q1_odd = [0.0; 3];
    let mut ji_even = [0.0; 3];
    let mut ji_odd = [0.0; 3];
    let mut jq_even = [0.0; 3];
    let mut jq_odd = [0.0; 3];

    // Previous values for IIR highpass feedback
    let mut prev_detrender_even = 0.0;
    let mut prev_detrender_odd = 0.0;
    let mut prev_detrender_input_even = 0.0;
    let mut prev_detrender_input_odd = 0.0;
    let mut prev_q1_even = 0.0;
    let mut prev_q1_odd = 0.0;
    let mut prev_q1_input_even = 0.0;
    let mut prev_q1_input_odd = 0.0;
    let mut prev_ji_even = 0.0;
    let mut prev_ji_odd = 0.0;
    let mut prev_ji_input_even = 0.0;
    let mut prev_ji_input_odd = 0.0;
    let mut prev_jq_even = 0.0;
    let mut prev_jq_odd = 0.0;
    let mut prev_jq_input_even = 0.0;
    let mut prev_jq_input_odd = 0.0;

    let mut hilbert_idx = 0;
    let mut prev_phase = 0.0;
    let mut mama_val = 0.0;
    let mut fama_val = 0.0;

    // WMA smoother state (10-period weighted moving average)
    let mut trailing_wma_idx = 0;
    let mut period_wma_sub;
    let mut period_wma_sum;
    let mut trailing_wma_value = 0.0;

    // Initialize WMA with first 3 bars
    period_wma_sub = input[0];
    period_wma_sum = input[0];
    period_wma_sub += input[1];
    period_wma_sum += input[1] * 2.0;
    period_wma_sub += input[2];
    period_wma_sum += input[2] * 3.0;

    // Process from bar 3 (after WMA init) through bar 9 to warm up
    for i in 3..12 {
        let today_value = input[i];
        period_wma_sub += today_value;
        period_wma_sub -= trailing_wma_value;
        period_wma_sum += today_value * 4.0;
        trailing_wma_value = input[trailing_wma_idx];
        trailing_wma_idx += 1;
        let _smoothed_value = period_wma_sum * 0.1;
        period_wma_sum -= period_wma_sub;
    }

    // Main processing loop from bar 10 onward (lookback = 32, output starts at 32)
    for i in 12..len {
        let adjusted_prev_period = 0.075 * period + 0.54;
        let today_value = input[i];

        // Update WMA smoother
        period_wma_sub += today_value;
        period_wma_sub -= trailing_wma_value;
        period_wma_sum += today_value * 4.0;
        trailing_wma_value = input[trailing_wma_idx];
        trailing_wma_idx += 1;
        let smoothed_value = period_wma_sum * 0.1;
        period_wma_sum -= period_wma_sub;

        let phase_degrees;

        if i % 2 == 0 {
            // ---- Even bar processing ----
            // Detrender IIR highpass
            let mut detrender_val = -detrender_even[hilbert_idx];
            detrender_even[hilbert_idx] = a_coeff * smoothed_value;
            detrender_val += a_coeff * smoothed_value;
            detrender_val -= prev_detrender_even;
            prev_detrender_even = b_coeff * prev_detrender_input_even;
            detrender_val += prev_detrender_even;
            prev_detrender_input_even = smoothed_value;
            detrender_val *= adjusted_prev_period;

            // Q1 IIR highpass
            let mut q1_val = -q1_even[hilbert_idx];
            q1_even[hilbert_idx] = a_coeff * detrender_val;
            q1_val += a_coeff * detrender_val;
            q1_val -= prev_q1_even;
            prev_q1_even = b_coeff * prev_q1_input_even;
            q1_val += prev_q1_even;
            prev_q1_input_even = detrender_val;
            q1_val *= adjusted_prev_period;

            // jI IIR highpass
            let mut ji_val = -ji_even[hilbert_idx];
            ji_even[hilbert_idx] = a_coeff * i1_for_even_prev3;
            ji_val += a_coeff * i1_for_even_prev3;
            ji_val -= prev_ji_even;
            prev_ji_even = b_coeff * prev_ji_input_even;
            ji_val += prev_ji_even;
            prev_ji_input_even = i1_for_even_prev3;
            ji_val *= adjusted_prev_period;

            // jQ IIR highpass
            let mut jq_val = -jq_even[hilbert_idx];
            jq_even[hilbert_idx] = a_coeff * q1_val;
            jq_val += a_coeff * q1_val;
            jq_val -= prev_jq_even;
            prev_jq_even = b_coeff * prev_jq_input_even;
            jq_val += prev_jq_even;
            prev_jq_input_even = q1_val;
            jq_val *= adjusted_prev_period;

            // Advance circular buffer index
            hilbert_idx = if hilbert_idx == 2 { 0 } else { hilbert_idx + 1 };

            // IIR recursive filtering for Q2 and I2
            let q2 = 0.2 * (q1_val + ji_val) + 0.8 * prev_q2;
            let i2 = 0.2 * (i1_for_even_prev3 - jq_val) + 0.8 * prev_i2;

            // Update I1 delay lines for next odd bar
            i1_for_odd_prev3 = i1_for_odd_prev2;
            i1_for_odd_prev2 = detrender_val;

            // Phase: atan(Q1 / I1ForEvenPrev3) in degrees
            phase_degrees = if i1_for_even_prev3 != 0.0 {
                (q1_val / i1_for_even_prev3).atan() * rad2deg
            } else {
                0.0
            };

            // Re/Im use OLD prevQ2/prevI2 (before update), matching TA-Lib
            re = 0.8 * re + 0.2 * (i2 * prev_i2 + q2 * prev_q2);
            im = 0.8 * im + 0.2 * (i2 * prev_q2 - q2 * prev_i2);
            prev_q2 = q2;
            prev_i2 = i2;
        } else {
            // ---- Odd bar processing ----
            // Detrender IIR highpass
            let mut detrender_val = -detrender_odd[hilbert_idx];
            detrender_odd[hilbert_idx] = a_coeff * smoothed_value;
            detrender_val += a_coeff * smoothed_value;
            detrender_val -= prev_detrender_odd;
            prev_detrender_odd = b_coeff * prev_detrender_input_odd;
            detrender_val += prev_detrender_odd;
            prev_detrender_input_odd = smoothed_value;
            detrender_val *= adjusted_prev_period;

            // Q1 IIR highpass
            let mut q1_val = -q1_odd[hilbert_idx];
            q1_odd[hilbert_idx] = a_coeff * detrender_val;
            q1_val += a_coeff * detrender_val;
            q1_val -= prev_q1_odd;
            prev_q1_odd = b_coeff * prev_q1_input_odd;
            q1_val += prev_q1_odd;
            prev_q1_input_odd = detrender_val;
            q1_val *= adjusted_prev_period;

            // jI IIR highpass
            let mut ji_val = -ji_odd[hilbert_idx];
            ji_odd[hilbert_idx] = a_coeff * i1_for_odd_prev3;
            ji_val += a_coeff * i1_for_odd_prev3;
            ji_val -= prev_ji_odd;
            prev_ji_odd = b_coeff * prev_ji_input_odd;
            ji_val += prev_ji_odd;
            prev_ji_input_odd = i1_for_odd_prev3;
            ji_val *= adjusted_prev_period;

            // jQ IIR highpass
            let mut jq_val = -jq_odd[hilbert_idx];
            jq_odd[hilbert_idx] = a_coeff * q1_val;
            jq_val += a_coeff * q1_val;
            jq_val -= prev_jq_odd;
            prev_jq_odd = b_coeff * prev_jq_input_odd;
            jq_val += prev_jq_odd;
            prev_jq_input_odd = q1_val;
            jq_val *= adjusted_prev_period;

            // IIR recursive filtering for Q2 and I2
            let q2 = 0.2 * (q1_val + ji_val) + 0.8 * prev_q2;
            let i2 = 0.2 * (i1_for_odd_prev3 - jq_val) + 0.8 * prev_i2;

            // Update I1 delay lines for next even bar
            i1_for_even_prev3 = i1_for_even_prev2;
            i1_for_even_prev2 = detrender_val;

            // Phase: atan(Q1 / I1ForOddPrev3) in degrees
            phase_degrees = if i1_for_odd_prev3 != 0.0 {
                (q1_val / i1_for_odd_prev3).atan() * rad2deg
            } else {
                0.0
            };

            // Re/Im use OLD prevQ2/prevI2 (before update), matching TA-Lib
            re = 0.8 * re + 0.2 * (i2 * prev_i2 + q2 * prev_q2);
            im = 0.8 * im + 0.2 * (i2 * prev_q2 - q2 * prev_i2);
            prev_q2 = q2;
            prev_i2 = i2;
        }

        // Delta Phase
        let mut delta_phase = prev_phase - phase_degrees;
        prev_phase = phase_degrees;

        // Clamp delta phase to >= 1.0
        if delta_phase < 1.0 {
            delta_phase = 1.0;
        }

        // Compute alpha
        let alpha = if delta_phase > 1.0 {
            let temp = fast_limit / delta_phase;
            if temp < slow_limit {
                slow_limit
            } else {
                temp
            }
        } else {
            fast_limit
        };

        // Update MAMA and FAMA
        mama_val = (1.0 - alpha) * mama_val + alpha * today_value;
        let half_alpha = alpha * 0.5;
        fama_val = (1.0 - half_alpha) * fama_val + half_alpha * mama_val;

        // Store output (valid from bar 32 onward)
        if i >= 32 {
            mama_values[i] = mama_val;
            fama_values[i] = fama_val;
        }

        // Adjust period for next bar (same as HT_DCPERIOD)
        let temp_period = period;
        if im != 0.0 && re != 0.0 {
            period = 360.0 / ((im / re).atan() * rad2deg);
        }

        let temp15 = 1.5 * temp_period;
        if period > temp15 {
            period = temp15;
        }
        let temp067 = 0.67 * temp_period;
        if period < temp067 {
            period = temp067;
        }
        if period < 6.0 {
            period = 6.0;
        } else if period > 50.0 {
            period = 50.0;
        }
        period = 0.2 * period + 0.8 * temp_period;
    }

    Ok(MamaResult {
        mama: mama_values,
        fama: fama_values,
    })
}

/// MAMA zero-copy variant: writes (mama, fama) into pre-allocated slices.
///
/// Reuses caller-provided buffers to avoid the two `Array1` allocations that
/// the array-returning version requires. Identical numerical output.
pub fn mama_into(
    input: &[f64],
    fast_limit: f64,
    slow_limit: f64,
    mama_out: &mut [f64],
    fama_out: &mut [f64],
) -> Result<()> {
    validate_input(input.len(), 32)?;

    if fast_limit <= slow_limit {
        return Err(TaError::InvalidParameter {
            name: "fast_limit".to_string(),
            constraint: "greater than slow_limit".to_string(),
        });
    }
    if fast_limit > 1.0 || fast_limit <= 0.0 {
        return Err(TaError::InvalidParameter {
            name: "fast_limit".to_string(),
            constraint: "between 0 and 1".to_string(),
        });
    }
    if slow_limit <= 0.0 || slow_limit >= 1.0 {
        return Err(TaError::InvalidParameter {
            name: "slow_limit".to_string(),
            constraint: "between 0 and 1".to_string(),
        });
    }
    let len = input.len();
    if mama_out.len() != len || fama_out.len() != len {
        return Err(TaError::InvalidParameter {
            name: "mama_out/fama_out".to_string(),
            constraint: "must each have the same length as input".to_string(),
        });
    }

    // Initialise outputs to NaN.
    for v in mama_out.iter_mut() {
        *v = f64::NAN;
    }
    for v in fama_out.iter_mut() {
        *v = f64::NAN;
    }

    // Faithful TA-Lib MAMA implementation using IIR recursive Hilbert Transform.
    let rad2deg = 180.0 / (4.0 * (1.0f64).atan());
    let a_coeff = 0.0962;
    let b_coeff = 0.5769;

    // IIR filter state
    let mut prev_q2 = 0.0;
    let mut prev_i2 = 0.0;
    let mut re = 0.0;
    let mut im = 0.0;
    let mut period = 0.0;

    // Delay lines for I1 (detrender delayed by 2 bars for each parity)
    let mut i1_for_even_prev3 = 0.0;
    let mut i1_for_odd_prev3 = 0.0;
    let mut i1_for_even_prev2 = 0.0;
    let mut i1_for_odd_prev2 = 0.0;

    // 3-element circular buffers for IIR highpass filters
    let mut detrender_even = [0.0; 3];
    let mut detrender_odd = [0.0; 3];
    let mut q1_even = [0.0; 3];
    let mut q1_odd = [0.0; 3];
    let mut ji_even = [0.0; 3];
    let mut ji_odd = [0.0; 3];
    let mut jq_even = [0.0; 3];
    let mut jq_odd = [0.0; 3];

    // Previous values for IIR highpass feedback
    let mut prev_detrender_even = 0.0;
    let mut prev_detrender_odd = 0.0;
    let mut prev_detrender_input_even = 0.0;
    let mut prev_detrender_input_odd = 0.0;
    let mut prev_q1_even = 0.0;
    let mut prev_q1_odd = 0.0;
    let mut prev_q1_input_even = 0.0;
    let mut prev_q1_input_odd = 0.0;
    let mut prev_ji_even = 0.0;
    let mut prev_ji_odd = 0.0;
    let mut prev_ji_input_even = 0.0;
    let mut prev_ji_input_odd = 0.0;
    let mut prev_jq_even = 0.0;
    let mut prev_jq_odd = 0.0;
    let mut prev_jq_input_even = 0.0;
    let mut prev_jq_input_odd = 0.0;

    let mut hilbert_idx = 0;
    let mut prev_phase = 0.0;
    let mut mama_val = 0.0;
    let mut fama_val = 0.0;

    // WMA smoother state (10-period weighted moving average)
    let mut trailing_wma_idx = 0;
    let mut period_wma_sub;
    let mut period_wma_sum;
    let mut trailing_wma_value = 0.0;

    // Initialize WMA with first 3 bars
    period_wma_sub = input[0];
    period_wma_sum = input[0];
    period_wma_sub += input[1];
    period_wma_sum += input[1] * 2.0;
    period_wma_sub += input[2];
    period_wma_sum += input[2] * 3.0;

    // Process from bar 3 (after WMA init) through bar 9 to warm up
    for i in 3..12 {
        let today_value = input[i];
        period_wma_sub += today_value;
        period_wma_sub -= trailing_wma_value;
        period_wma_sum += today_value * 4.0;
        trailing_wma_value = input[trailing_wma_idx];
        trailing_wma_idx += 1;
        let _smoothed_value = period_wma_sum * 0.1;
        period_wma_sum -= period_wma_sub;
    }

    // Main processing loop from bar 12 onward (lookback = 32, output starts at 32)
    for i in 12..len {
        let adjusted_prev_period = 0.075 * period + 0.54;
        let today_value = input[i];

        // Update WMA smoother
        period_wma_sub += today_value;
        period_wma_sub -= trailing_wma_value;
        period_wma_sum += today_value * 4.0;
        trailing_wma_value = input[trailing_wma_idx];
        trailing_wma_idx += 1;
        let smoothed_value = period_wma_sum * 0.1;
        period_wma_sum -= period_wma_sub;

        let phase_degrees;

        if i % 2 == 0 {
            // ---- Even bar processing ----
            // Detrender IIR highpass
            let mut detrender_val = -detrender_even[hilbert_idx];
            detrender_even[hilbert_idx] = a_coeff * smoothed_value;
            detrender_val += a_coeff * smoothed_value;
            detrender_val -= prev_detrender_even;
            prev_detrender_even = b_coeff * prev_detrender_input_even;
            detrender_val += prev_detrender_even;
            prev_detrender_input_even = smoothed_value;
            detrender_val *= adjusted_prev_period;

            // Q1 IIR highpass
            let mut q1_val = -q1_even[hilbert_idx];
            q1_even[hilbert_idx] = a_coeff * detrender_val;
            q1_val += a_coeff * detrender_val;
            q1_val -= prev_q1_even;
            prev_q1_even = b_coeff * prev_q1_input_even;
            q1_val += prev_q1_even;
            prev_q1_input_even = detrender_val;
            q1_val *= adjusted_prev_period;

            // jI IIR highpass
            let mut ji_val = -ji_even[hilbert_idx];
            ji_even[hilbert_idx] = a_coeff * i1_for_even_prev3;
            ji_val += a_coeff * i1_for_even_prev3;
            ji_val -= prev_ji_even;
            prev_ji_even = b_coeff * prev_ji_input_even;
            ji_val += prev_ji_even;
            prev_ji_input_even = i1_for_even_prev3;
            ji_val *= adjusted_prev_period;

            // jQ IIR highpass
            let mut jq_val = -jq_even[hilbert_idx];
            jq_even[hilbert_idx] = a_coeff * q1_val;
            jq_val += a_coeff * q1_val;
            jq_val -= prev_jq_even;
            prev_jq_even = b_coeff * prev_jq_input_even;
            jq_val += prev_jq_even;
            prev_jq_input_even = q1_val;
            jq_val *= adjusted_prev_period;

            // Advance circular buffer index
            hilbert_idx = if hilbert_idx == 2 { 0 } else { hilbert_idx + 1 };

            // IIR recursive filtering for Q2 and I2
            let q2 = 0.2 * (q1_val + ji_val) + 0.8 * prev_q2;
            let i2 = 0.2 * (i1_for_even_prev3 - jq_val) + 0.8 * prev_i2;

            // Update I1 delay lines for next odd bar
            i1_for_odd_prev3 = i1_for_odd_prev2;
            i1_for_odd_prev2 = detrender_val;

            // Phase: atan(Q1 / I1ForEvenPrev3) in degrees
            phase_degrees = if i1_for_even_prev3 != 0.0 {
                (q1_val / i1_for_even_prev3).atan() * rad2deg
            } else {
                0.0
            };

            // Re/Im use OLD prevQ2/prevI2 (before update), matching TA-Lib
            re = 0.8 * re + 0.2 * (i2 * prev_i2 + q2 * prev_q2);
            im = 0.8 * im + 0.2 * (i2 * prev_q2 - q2 * prev_i2);
            prev_q2 = q2;
            prev_i2 = i2;
        } else {
            // ---- Odd bar processing ----
            // Detrender IIR highpass
            let mut detrender_val = -detrender_odd[hilbert_idx];
            detrender_odd[hilbert_idx] = a_coeff * smoothed_value;
            detrender_val += a_coeff * smoothed_value;
            detrender_val -= prev_detrender_odd;
            prev_detrender_odd = b_coeff * prev_detrender_input_odd;
            detrender_val += prev_detrender_odd;
            prev_detrender_input_odd = smoothed_value;
            detrender_val *= adjusted_prev_period;

            // Q1 IIR highpass
            let mut q1_val = -q1_odd[hilbert_idx];
            q1_odd[hilbert_idx] = a_coeff * detrender_val;
            q1_val += a_coeff * detrender_val;
            q1_val -= prev_q1_odd;
            prev_q1_odd = b_coeff * prev_q1_input_odd;
            q1_val += prev_q1_odd;
            prev_q1_input_odd = detrender_val;
            q1_val *= adjusted_prev_period;

            // jI IIR highpass
            let mut ji_val = -ji_odd[hilbert_idx];
            ji_odd[hilbert_idx] = a_coeff * i1_for_odd_prev3;
            ji_val += a_coeff * i1_for_odd_prev3;
            ji_val -= prev_ji_odd;
            prev_ji_odd = b_coeff * prev_ji_input_odd;
            ji_val += prev_ji_odd;
            prev_ji_input_odd = i1_for_odd_prev3;
            ji_val *= adjusted_prev_period;

            // jQ IIR highpass
            let mut jq_val = -jq_odd[hilbert_idx];
            jq_odd[hilbert_idx] = a_coeff * q1_val;
            jq_val += a_coeff * q1_val;
            jq_val -= prev_jq_odd;
            prev_jq_odd = b_coeff * prev_jq_input_odd;
            jq_val += prev_jq_odd;
            prev_jq_input_odd = q1_val;
            jq_val *= adjusted_prev_period;

            // IIR recursive filtering for Q2 and I2
            let q2 = 0.2 * (q1_val + ji_val) + 0.8 * prev_q2;
            let i2 = 0.2 * (i1_for_odd_prev3 - jq_val) + 0.8 * prev_i2;

            // Update I1 delay lines for next even bar
            i1_for_even_prev3 = i1_for_even_prev2;
            i1_for_even_prev2 = detrender_val;

            // Phase: atan(Q1 / I1ForOddPrev3) in degrees
            phase_degrees = if i1_for_odd_prev3 != 0.0 {
                (q1_val / i1_for_odd_prev3).atan() * rad2deg
            } else {
                0.0
            };

            // Re/Im use OLD prevQ2/prevI2 (before update), matching TA-Lib
            re = 0.8 * re + 0.2 * (i2 * prev_i2 + q2 * prev_q2);
            im = 0.8 * im + 0.2 * (i2 * prev_q2 - q2 * prev_i2);
            prev_q2 = q2;
            prev_i2 = i2;
        }

        // Delta Phase
        let mut delta_phase = prev_phase - phase_degrees;
        prev_phase = phase_degrees;

        // Clamp delta phase to >= 1.0
        if delta_phase < 1.0 {
            delta_phase = 1.0;
        }

        // Compute alpha
        let alpha = if delta_phase > 1.0 {
            let temp = fast_limit / delta_phase;
            if temp < slow_limit {
                slow_limit
            } else {
                temp
            }
        } else {
            fast_limit
        };

        // Update MAMA and FAMA
        mama_val = (1.0 - alpha) * mama_val + alpha * today_value;
        let half_alpha = alpha * 0.5;
        fama_val = (1.0 - half_alpha) * fama_val + half_alpha * mama_val;

        // Store output (valid from bar 32 onward)
        if i >= 32 {
            mama_out[i] = mama_val;
            fama_out[i] = fama_val;
        }

        // Adjust period for next bar (same as HT_DCPERIOD)
        let temp_period = period;
        if im != 0.0 && re != 0.0 {
            period = 360.0 / ((im / re).atan() * rad2deg);
        }

        let temp15 = 1.5 * temp_period;
        if period > temp15 {
            period = temp15;
        }
        let temp067 = 0.67 * temp_period;
        if period < temp067 {
            period = temp067;
        }
        if period < 6.0 {
            period = 6.0;
        } else if period > 50.0 {
            period = 50.0;
        }
        period = 0.2 * period + 0.8 * temp_period;
    }

    Ok(())
}

/// T3 Moving Average (T3)
///
/// A moving average that uses exponential smoothing with a volume factor
/// to reduce lag and improve signal quality.
///
/// # Algorithm
/// T3 uses 6 EMAs and combines them with coefficients derived from the volume factor:
/// T3 = c1 * EMA6 + c2 * EMA5 + c3 * EMA4 + c4 * EMA3
///
/// where:
/// - c1 = -v³
/// - c2 = 3v² + v³
/// - c3 = -6v² - 3v³
/// - c4 = 1 + 3v + v³ + 3v²
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period (must be >= 1)
/// * `vfactor` - Volume factor (0 to 1, default: 0.7)
///   - Lower values: smoother but more lag
///   - Higher values: more responsive but less smooth
///
/// # Returns
/// Array of T3 values (first values are NaN until enough data for 6 EMAs)
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close: Vec<f64> = (1..=30).map(|x| x as f64).collect();
/// let result = indicators::t3(&close, 5, 0.7).unwrap();
/// assert_eq!(result.len(), 30);
/// ```
pub fn t3(input: &[f64], period: usize, vfactor: f64) -> Result<Array1<f64>> {
    let mut output = vec![0.0; input.len()];
    t3_into(input, period, vfactor, &mut output)?;
    Ok(Array1::from_vec(output))
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn t3_tail_fma(
    input: &[f64],
    output: &mut [f64],
    start: usize,
    ema: [f64; 6],
    k: f64,
    one_minus_k: f64,
    coefficients: [f64; 4],
) {
    let (mut ema0, mut ema1, mut ema2, mut ema3, mut ema4, mut ema5) =
        (ema[0], ema[1], ema[2], ema[3], ema[4], ema[5]);
    let [c1, c2, c3, c4] = coefficients;
    for i in start..input.len() {
        ema0 = input[i].mul_add(k, ema0 * one_minus_k);
        ema1 = ema0.mul_add(k, ema1 * one_minus_k);
        ema2 = ema1.mul_add(k, ema2 * one_minus_k);
        ema3 = ema2.mul_add(k, ema3 * one_minus_k);
        ema4 = ema3.mul_add(k, ema4 * one_minus_k);
        ema5 = ema4.mul_add(k, ema5 * one_minus_k);
        output[i] = c1 * ema5 + c2 * ema4 + c3 * ema3 + c4 * ema2;
    }
}

/// Compute T3 directly into a caller-owned buffer.
///
/// The Python hot path uses this form with uninitialized storage so the
/// warm-up prefix is written once without first clearing the full output.
#[inline(always)]
pub fn t3_into(input: &[f64], period: usize, vfactor: f64, output: &mut [f64]) -> Result<()> {
    if period == 0 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    if !(0.0..=1.0).contains(&vfactor) {
        return Err(TaError::InvalidParameter {
            name: "vfactor".to_string(),
            constraint: "between 0 and 1".to_string(),
        });
    }

    let lookback = 6 * period.saturating_sub(1);
    validate_input(input.len(), lookback + 1)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    // T3 coefficients matching TA-Lib ta_T3.c
    let c1 = -vfactor * vfactor * vfactor;
    let c2 = 3.0 * vfactor * vfactor + 3.0 * vfactor * vfactor * vfactor;
    let c3 = -6.0 * vfactor * vfactor - 3.0 * vfactor - 3.0 * vfactor * vfactor * vfactor;
    let c4 = 1.0 + 3.0 * vfactor + vfactor * vfactor * vfactor + 3.0 * vfactor * vfactor;

    let len = input.len();
    output[..lookback].fill(f64::NAN);
    let k = crate::utils::smoothing_factor(period);
    let one_minus_k = 1.0 - k;

    // Each EMA stage is seeded from the first `period` valid values of the
    // preceding stage. Keep only the six recursive states and seed sums: the
    // stage-start guard prevents the zero-filled warm-up bug of the old fused
    // loop without allocating six full intermediate arrays.
    let mut ema = [0.0; 6];
    let mut sums = [0.0; 6];
    for i in 0..=lookback {
        let mut value = input[i];
        for stage in 0..6 {
            let stage_start = stage * (period - 1);
            if i < stage_start {
                break;
            }
            if i < stage_start + period - 1 {
                sums[stage] += value;
                break;
            }
            if i == stage_start + period - 1 {
                sums[stage] += value;
                ema[stage] = sums[stage] / period as f64;
            } else {
                ema[stage] = value * k + ema[stage] * one_minus_k;
            }
            value = ema[stage];
        }
        if i >= lookback {
            output[i] = c1 * ema[5] + c2 * ema[4] + c3 * ema[3] + c4 * ema[2];
        }
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if len.saturating_sub(lookback + 1) >= 256 && std::is_x86_feature_detected!("fma") {
        // SAFETY: the CPU feature is checked immediately before dispatch, and
        // the helper writes only the already initialized steady-state suffix.
        unsafe {
            t3_tail_fma(
                input,
                output,
                lookback + 1,
                ema,
                k,
                one_minus_k,
                [c1, c2, c3, c4],
            );
        }
        return Ok(());
    }

    let (mut ema0, mut ema1, mut ema2, mut ema3, mut ema4, mut ema5) =
        (ema[0], ema[1], ema[2], ema[3], ema[4], ema[5]);
    // Once all six stages are seeded, the hot tail is a fixed dependency
    // chain. Keep it branch-free and unrolled instead of rechecking six
    // warm-up conditions for every bar.
    for i in (lookback + 1)..len {
        ema0 = input[i] * k + ema0 * one_minus_k;
        ema1 = ema0 * k + ema1 * one_minus_k;
        ema2 = ema1 * k + ema2 * one_minus_k;
        ema3 = ema2 * k + ema3 * one_minus_k;
        ema4 = ema3 * k + ema4 * one_minus_k;
        ema5 = ema4 * k + ema5 * one_minus_k;
        output[i] = c1 * ema5 + c2 * ema4 + c3 * ema3 + c4 * ema2;
    }
    Ok(())
}

/// Hull Moving Average (HMA)
///
/// HMA = WMA(2 * WMA(n/2) - WMA(n), sqrt(n))
///
/// Reduces lag compared to traditional moving averages by combining weighted
/// averages at multiple time scales.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period (must be at least 2)
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = indicators::hma(&close, 4).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn hma(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period < 2 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 2 for HMA".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    let finite_input = if input.len() >= 8_192 {
        crate::math::simd_ops::simd_first_non_finite(input).is_none()
    } else {
        input.iter().all(|value| value.is_finite())
    };
    if finite_input {
        return hma_finite(input, period);
    }

    let half_period = period / 2;
    let sqrt_period = (period as f64).sqrt().round() as usize;
    let wma_half = moving_avg::wma(input, half_period)?;
    let wma_full = moving_avg::wma(input, period)?;

    let len = input.len();
    let diff_start = period - 1;
    if diff_start >= len {
        return Ok(init_output(len));
    }

    let diff: Vec<f64> = (diff_start..len)
        .map(|i| {
            if wma_half[i].is_nan() || wma_full[i].is_nan() {
                f64::NAN
            } else {
                2.0 * wma_half[i] - wma_full[i]
            }
        })
        .collect();

    if diff.len() < sqrt_period {
        return Ok(init_output(len));
    }

    let hma_inner = moving_avg::wma(&diff, sqrt_period)?;
    let hma_start = diff_start + sqrt_period - 1;
    if hma_start >= len {
        return Ok(init_output(len));
    }
    let mut output = Vec::with_capacity(len);
    output.resize(hma_start, f64::NAN);
    output.extend_from_slice(&hma_inner.as_slice().unwrap()[sqrt_period - 1..]);
    Ok(Array1::from_vec(output))
}

#[inline(always)]
fn hma_finite(input: &[f64], period: usize) -> Result<Array1<f64>> {
    let len = input.len();
    let half_period = period / 2;
    let sqrt_period = (period as f64).sqrt().round() as usize;
    let diff_start = period - 1;
    let diff_len = len - diff_start;
    let hma_start = diff_start + sqrt_period - 1;
    if diff_len < sqrt_period || hma_start >= len {
        return Ok(init_output(len));
    }

    // Stream the three WMA stages together. The earlier implementation wrote
    // two full intermediate arrays and read them back in separate passes. The
    // first two rolling WMAs need only their recurrence state; the final WMA
    // keeps its short history in the output's warm-up prefix until that prefix
    // is replaced with NaNs at the end.
    let mut output = crate::utils::uninit_output(len);
    let mut half = HmaWmaState::new(input, half_period);
    let mut full = HmaWmaState::new(input, period);
    let mut final_period_sub = 0.0;
    let mut final_period_sum = 0.0;
    let final_reseed_interval = sqrt_period.saturating_mul(8);
    let mut final_bars_since_reseed = final_reseed_interval;
    let mut final_trailing_value = 0.0;
    let mut final_head = 0usize;
    let mut final_tail = sqrt_period - 1;
    let mut diff_index = 0usize;
    let final_inverse_weight_sum = 1.0 / (sqrt_period * (sqrt_period + 1) / 2) as f64;
    let final_period_f64 = sqrt_period as f64;

    for index in half_period - 1..len {
        let half_value = half.next(input, index);
        if index < diff_start {
            continue;
        }
        let full_value = full.next(input, index);
        let diff = 2.0 * half_value - full_value;

        if sqrt_period == 1 {
            output[index] = diff;
            continue;
        }

        if diff_index < sqrt_period - 1 {
            output[diff_index] = diff;
            final_period_sub += diff;
            final_period_sum += diff * (diff_index + 1) as f64;
            diff_index += 1;
            continue;
        }

        final_period_sub += diff;
        final_period_sub -= final_trailing_value;
        final_period_sum += diff * final_period_f64;
        final_bars_since_reseed -= 1;
        output[final_tail] = diff;
        final_tail += 1;
        if final_tail == sqrt_period {
            final_tail = 0;
        }

        if final_bars_since_reseed == 0 {
            final_bars_since_reseed = final_reseed_interval;
            final_period_sub = 0.0;
            final_period_sum = 0.0;
            for weight in 0..sqrt_period {
                let ring_index = (final_head + weight) % sqrt_period;
                let value = output[ring_index];
                final_period_sub += value;
                final_period_sum += value * (weight + 1) as f64;
            }
        }

        final_trailing_value = output[final_head];
        final_head += 1;
        if final_head == sqrt_period {
            final_head = 0;
        }
        let final_value = final_period_sum * final_inverse_weight_sum;
        final_period_sum -= final_period_sub;
        output[index] = final_value;
    }

    output[..hma_start].fill(f64::NAN);
    Ok(Array1::from_vec(output))
}

/// State for one finite HMA WMA stage. The update order and periodic reseed
/// match `wma_finite_into`, so fusing the stages does not change their values.
struct HmaWmaState {
    period: usize,
    inverse_weight_sum: f64,
    period_sub: f64,
    period_sum: f64,
    bars_since_reseed: usize,
    trailing_value: f64,
    trailing_index: usize,
}

impl HmaWmaState {
    #[inline]
    fn new(input: &[f64], period: usize) -> Self {
        let lookback = period - 1;
        let mut period_sub = 0.0;
        let mut period_sum = 0.0;
        for (weight, &value) in input[..lookback].iter().enumerate() {
            period_sub += value;
            period_sum += value * (weight + 1) as f64;
        }
        Self {
            period,
            inverse_weight_sum: 1.0 / (period * (period + 1) / 2) as f64,
            period_sub,
            period_sum,
            bars_since_reseed: period.saturating_mul(8),
            trailing_value: 0.0,
            trailing_index: 0,
        }
    }

    #[inline(always)]
    fn next(&mut self, input: &[f64], index: usize) -> f64 {
        let value = input[index];
        self.period_sub += value;
        self.period_sub -= self.trailing_value;
        self.period_sum += value * self.period as f64;
        self.bars_since_reseed -= 1;
        if self.bars_since_reseed == 0 {
            self.bars_since_reseed = self.period.saturating_mul(8);
            self.period_sub = 0.0;
            self.period_sum = 0.0;
            for (weight, &window_value) in input[index + 1 - self.period..=index].iter().enumerate()
            {
                self.period_sub += window_value;
                self.period_sum += window_value * (weight + 1) as f64;
            }
        }
        self.trailing_value = input[self.trailing_index];
        self.trailing_index += 1;
        let result = self.period_sum * self.inverse_weight_sum;
        self.period_sum -= self.period_sub;
        result
    }
}

/// Arnaud Legoux Moving Average (ALMA)
///
/// Applies a Gaussian-weighted moving average with configurable offset and width.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback period
/// * `offset_factor` - Gaussian peak offset (default: 0.85), maps to `offset = offset_factor * (period - 1)`
/// * `sigma` - Gaussian width control (default: 6.0, must be > 0)
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = indicators::alma(&close, 3, 0.85, 6.0).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn alma(input: &[f64], period: usize, offset_factor: f64, sigma: f64) -> Result<Array1<f64>> {
    moving_avg::alma(input, period, sigma, offset_factor)
}

/// Variable Index Dynamic Average (VIDYA)
///
/// Adaptive EMA whose smoothing constant scales with the absolute Chande Momentum
/// Oscillator (CMO) ratio.
///
/// VIDYA\[t\] = alpha * |CMO_ratio| * price\[t\] + (1 - alpha * |CMO_ratio|) * VIDYA\[t-1\]
/// where alpha = 2 / (long_period + 1).
///
/// # Arguments
/// * `input` - Input data series
/// * `short_period` - CMO lookback period
/// * `long_period` - EMA smoothing period
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = indicators::vidya(&close, 3, 5).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn vidya(input: &[f64], short_period: usize, long_period: usize) -> Result<Array1<f64>> {
    if short_period == 0 || long_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "short_period/long_period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    moving_avg::vidya(input, long_period, short_period)
}

/// Fractal Adaptive Moving Average (FRAMA)
///
/// Adjusts EMA smoothing via fractal dimension: responsive in trends, smooth in ranges.
///
/// alpha = exp(-4.6 * (D - 1)) where D is estimated from price range fractal geometry.
///
/// # Arguments
/// * `input` - Input data series
/// * `period` - Lookback window (must be even and at least 4)
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close: Vec<f64> = (1..=20).map(|x| x as f64).collect();
/// let result = indicators::frama(&close, 4).unwrap();
/// assert_eq!(result.len(), 20);
/// ```
pub fn frama(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period < 4 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 4 for FRAMA".to_string(),
        });
    }
    if !period.is_multiple_of(2) {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "even number for FRAMA".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    let len = input.len();
    let half = period / 2;
    let log2 = std::f64::consts::LN_2;
    let mut output = init_output(len);

    output[period - 1] = input[period - 1];

    let mut max1 = input[1..1 + half]
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let mut min1 = input[1..1 + half]
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let mut max2 = input[1 + half..=period]
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let mut min2 = input[1 + half..=period]
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let mut max3 = input[1..=period]
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let mut min3 = input[1..=period]
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);

    for i in period..len {
        let n1 = (max1 - min1) / half as f64;
        let n2 = (max2 - min2) / half as f64;
        let n3 = (max3 - min3) / period as f64;

        let alpha = if n1 > 0.0 && n2 > 0.0 && n3 > 0.0 {
            let d = ((n1 + n2).ln() - n3.ln()) / log2;
            (-4.6 * (d - 1.0)).exp().clamp(0.01, 1.0)
        } else {
            0.01
        };

        let prev = output[i - 1];
        if !prev.is_nan() && !input[i].is_nan() {
            output[i] = alpha * input[i] + (1.0 - alpha) * prev;
        }

        if i + 1 >= len {
            break;
        }

        let evicted_first = input[i + 1 - period];
        let added_first = input[i + 1 - half];
        let evicted_second = input[i + 1 - half];
        let added_second = input[i + 1];
        let evicted_window = input[i + 1 - period];
        let added_window = input[i + 1];

        if added_first > max1 {
            max1 = added_first;
        } else if evicted_first == max1 {
            max1 = input[i + 2 - period..i + 2 - half]
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
        }
        if added_first < min1 {
            min1 = added_first;
        } else if evicted_first == min1 {
            min1 = input[i + 2 - period..i + 2 - half]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
        }

        if added_second > max2 {
            max2 = added_second;
        } else if evicted_second == max2 {
            max2 = input[i + 2 - half..=i + 1]
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
        }
        if added_second < min2 {
            min2 = added_second;
        } else if evicted_second == min2 {
            min2 = input[i + 2 - half..=i + 1]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
        }

        if added_window > max3 {
            max3 = added_window;
        } else if evicted_window == max3 {
            max3 = input[i + 2 - period..=i + 1]
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
        }
        if added_window < min3 {
            min3 = added_window;
        } else if evicted_window == min3 {
            min3 = input[i + 2 - period..=i + 1]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
        }
    }

    Ok(output)
}

/// Bollinger Bands zero-copy variant: writes (middle, upper, lower) into pre-allocated slices.
pub fn bbands_into(
    input: &[f64],
    period: usize,
    nb_dev_up: f64,
    nb_dev_dn: f64,
    middle: &mut [f64],
    upper: &mut [f64],
    lower: &mut [f64],
) -> Result<()> {
    if period < 2 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    let len = input.len();
    if middle.len() != len || upper.len() != len || lower.len() != len {
        return Err(TaError::InvalidParameter {
            name: "output slices".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    // See `bbands`: a leading non-finite run is an upstream warm-up prefix, not
    // bad input. Recurse on the valid tail and leave the (larger) warm-up as NaN.
    let start = crate::math::leading_warmup(input);
    let interior = input[start..]
        .iter()
        .position(|v| !v.is_finite())
        .map(|offset| offset + start);
    if let Some(idx) = interior {
        #[cfg(feature = "metrics")]
        crate::metrics::input_rejected("bbands_into", "non_finite");
        return Err(TaError::InvalidParameter {
            name: "input".to_string(),
            constraint: format!("non-finite value at index {idx}"),
        });
    }
    validate_input(len, period)?;

    if start > 0 {
        // The recursive call below writes every slot from `start + period - 1`
        // on and NaN-fills its own warm-up prefix, so this fill only has to
        // cover `[..start]`. When the valid tail is shorter than one window the
        // recursion does not run at all and the whole buffer has to read back
        // NaN, so the fill widens to `len` in that case only.
        let warm_end = if start + period <= len { start } else { len };
        middle[..warm_end].fill(f64::NAN);
        upper[..warm_end].fill(f64::NAN);
        lower[..warm_end].fill(f64::NAN);
        if start + period <= len {
            let (input_tail, middle_tail) = (&input[start..], &mut middle[start..]);
            let (upper_tail, lower_tail) = (&mut upper[start..], &mut lower[start..]);
            bbands_into(
                input_tail,
                period,
                nb_dev_up,
                nb_dev_dn,
                middle_tail,
                upper_tail,
                lower_tail,
            )?;
        }
        return Ok(());
    }

    bbands_sma_into(input, period, nb_dev_up, nb_dev_dn, middle, upper, lower);

    Ok(())
}

/// DEMA zero-copy variant: writes result into pre-allocated slice.
pub fn dema_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    let result = dema(input, period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    output.copy_from_slice(result.as_slice().unwrap());
    Ok(())
}

/// TEMA zero-copy variant: writes result into pre-allocated slice.
pub fn tema_into(input: &[f64], period: usize, output: &mut [f64]) -> Result<()> {
    let result = tema(input, period)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    output.copy_from_slice(result.as_slice().unwrap());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_bbands() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = bbands(&input, 5, 2.0, 2.0).unwrap();

        assert!(result.middle[0].is_nan());
        assert!(result.middle[4] > 0.0);
        assert!(result.upper[4] > result.middle[4]);
        assert!(result.lower[4] < result.middle[4]);
    }

    #[test]
    fn test_midpoint() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = midpoint(&input, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 2.0, epsilon = 1e-10);
    }

    #[test]
    fn test_midpoint14_into_matches_generic_across_block_boundaries() {
        for length in [14, 15, 27, 28, 29, 64] {
            let input: Vec<f64> = (0..length)
                .map(|index| 100.0 + ((index * 17) % 23) as f64)
                .collect();
            let expected = midpoint(&input, 14).unwrap();
            let mut actual = vec![0.0; input.len()];
            midpoint14_into(&input, &mut actual).unwrap();
            for (expected, actual) in expected.iter().zip(actual.iter()) {
                if expected.is_nan() {
                    assert!(actual.is_nan());
                } else {
                    assert_relative_eq!(*actual, *expected, epsilon = 1e-12);
                }
            }
        }
    }

    #[test]
    fn test_midprice() {
        let high = vec![10.0, 12.0, 14.0, 16.0, 18.0];
        let low = vec![8.0, 10.0, 12.0, 14.0, 16.0];
        let result = midprice(&high, &low, 3).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        // (max(10,12,14) + min(8,10,12)) / 2 = (14 + 8) / 2 = 11.0
        assert_relative_eq!(result[2], 11.0, epsilon = 1e-10);
    }

    #[test]
    fn test_midprice14_into_matches_generic() {
        for length in [14, 15, 27, 28, 29, 64] {
            let high: Vec<f64> = (0..length)
                .map(|index| 100.0 + ((index * 17) % 23) as f64)
                .collect();
            let low: Vec<f64> = high
                .iter()
                .enumerate()
                .map(|(index, value)| value - 1.0 - (index % 5) as f64)
                .collect();
            let expected = midprice(&high, &low, 14).unwrap();
            let mut actual = vec![0.0; high.len()];
            midprice14_into(&high, &low, &mut actual).unwrap();
            for (expected, actual) in expected.iter().zip(actual.iter()) {
                if expected.is_nan() {
                    assert!(actual.is_nan());
                } else {
                    assert_relative_eq!(*actual, *expected, epsilon = 1e-12);
                }
            }
        }
    }

    #[test]
    fn test_midprice14_into_ignores_nan_inside_windows() {
        let mut high: Vec<f64> = (0..80)
            .map(|index| 100.0 + ((index * 17) % 23) as f64)
            .collect();
        let mut low: Vec<f64> = high
            .iter()
            .enumerate()
            .map(|(index, value)| value - 1.0 - (index % 5) as f64)
            .collect();
        high[18] = f64::NAN;
        high[42] = f64::NAN;
        low[27] = f64::NAN;
        low[42] = f64::NAN;

        let mut actual = vec![0.0; high.len()];
        midprice14_into(&high, &low, &mut actual).unwrap();
        for index in 0..high.len() {
            if index < 13 {
                assert!(actual[index].is_nan());
                continue;
            }
            let start = index + 1 - 14;
            let highest = high[start..=index]
                .iter()
                .copied()
                .filter(|value| !value.is_nan())
                .reduce(f64::max);
            let lowest = low[start..=index]
                .iter()
                .copied()
                .filter(|value| !value.is_nan())
                .reduce(f64::min);
            match (highest, lowest) {
                (Some(highest), Some(lowest)) => {
                    assert_eq!(actual[index], (highest + lowest) * 0.5);
                }
                _ => assert!(actual[index].is_nan()),
            }
        }
    }

    #[test]
    fn test_midprice14_comparison_path_handles_interior_nans() {
        let mut high: Vec<f64> = (0..80)
            .map(|index| 100.0 + ((index * 17) % 23) as f64)
            .collect();
        let mut low: Vec<f64> = high
            .iter()
            .enumerate()
            .map(|(index, value)| value - 1.0 - (index % 5) as f64)
            .collect();
        // These are inside blocks; none is used to seed a prefix/suffix scan.
        high[18] = f64::NAN;
        low[32] = f64::NAN;

        let mut actual = vec![0.0; high.len()];
        midprice14_into(&high, &low, &mut actual).unwrap();
        for index in 0..high.len() {
            if index < 13 {
                assert!(actual[index].is_nan());
                continue;
            }
            let start = index + 1 - 14;
            let highest = high[start..=index]
                .iter()
                .copied()
                .filter(|value| !value.is_nan())
                .reduce(f64::max);
            let lowest = low[start..=index]
                .iter()
                .copied()
                .filter(|value| !value.is_nan())
                .reduce(f64::min);
            match (highest, lowest) {
                (Some(highest), Some(lowest)) => {
                    assert_eq!(actual[index], (highest + lowest) * 0.5);
                }
                _ => assert!(actual[index].is_nan()),
            }
        }
    }

    #[test]
    fn test_sar() {
        let high = vec![10.0, 11.0, 12.0, 13.0, 14.0];
        let low = vec![9.0, 10.0, 11.0, 12.0, 13.0];
        let result = sar(&high, &low, 0.02, 0.2).unwrap();

        assert!(result.sar[0].is_nan());
        assert!(!result.sar[1].is_nan());
        assert!(!result.sar[4].is_nan());
    }

    #[test]
    fn test_mama_into_matches_mama() {
        let input: Vec<f64> = (1..=50)
            .map(|x| 50.0 + (x as f64 * 0.1).sin() * 5.0)
            .collect();
        let expected = mama(&input, 0.5, 0.05).unwrap();
        let mut mama_out = vec![0.0; input.len()];
        let mut fama_out = vec![0.0; input.len()];
        mama_into(&input, 0.5, 0.05, &mut mama_out, &mut fama_out).unwrap();
        for i in 0..input.len() {
            let em = expected.mama[i];
            let am = mama_out[i];
            if em.is_nan() {
                assert!(am.is_nan());
            } else {
                assert!((em - am).abs() < 1e-9, "mama mismatch at {i}: {em} vs {am}");
            }
            let ef = expected.fama[i];
            let af = fama_out[i];
            if ef.is_nan() {
                assert!(af.is_nan());
            } else {
                assert!((ef - af).abs() < 1e-9, "fama mismatch at {i}: {ef} vs {af}");
            }
        }
    }

    #[test]
    fn test_mama() {
        let input: Vec<f64> = (0..50).map(|i| (i as f64 * 0.2).sin()).collect();
        let result = mama(&input, 0.5, 0.05).unwrap();
        assert_eq!(result.mama.len(), 50);
        assert_eq!(result.fama.len(), 50);
        assert!(result.mama.iter().any(|&x| !x.is_nan()));
        assert!(result.fama.iter().any(|&x| !x.is_nan()));
    }

    #[test]
    fn test_mama_insufficient_data() {
        let input: Vec<f64> = (0..5).map(|i| i as f64).collect();
        assert!(mama(&input, 0.5, 0.05).is_err());
    }

    #[test]
    fn test_mama_invalid_limits() {
        let input: Vec<f64> = (0..50).map(|i| (i as f64 * 0.2).sin()).collect();
        assert!(mama(&input, 0.05, 0.5).is_err());
        assert!(mama(&input, 1.5, 0.05).is_err());
        assert!(mama(&input, 0.5, -0.05).is_err());
    }

    #[test]
    fn test_t3() {
        let input = vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0,
        ];
        let result = t3(&input, 5, 0.7).unwrap();
        assert!(result[0].is_nan());
        assert!(result.iter().any(|&x| !x.is_nan()));
    }

    #[test]
    fn test_t3_invalid_vfactor() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert!(t3(&input, 3, -0.1).is_err());
        assert!(t3(&input, 3, 1.1).is_err());
    }

    #[test]
    fn test_t3_vfactor_zero() {
        let input = vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0,
        ];
        let result = t3(&input, 5, 0.0).unwrap();
        assert!(result.iter().any(|&x| !x.is_nan()));
    }

    #[test]
    fn test_t3_vfactor_one() {
        let input = vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0,
        ];
        let result = t3(&input, 5, 1.0).unwrap();
        assert!(result.iter().any(|&x| !x.is_nan()));
    }

    #[test]
    fn test_sma_export() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = sma(&input, 3).unwrap();
        assert!(result[2] > 0.0);
    }

    #[test]
    fn test_sma_into_export() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let expected = sma(&input, 3).unwrap();
        let mut output = vec![0.0; input.len()];
        sma_into(&input, 3, &mut output).unwrap();
        for (a, b) in expected.iter().zip(output.iter()) {
            if a.is_nan() {
                assert!(b.is_nan());
            } else {
                assert_relative_eq!(*a, *b, epsilon = 1e-15);
            }
        }
    }

    #[test]
    fn test_ema_into_export() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let expected = ema(&input, 3).unwrap();
        let mut output = vec![0.0; input.len()];
        ema_into(&input, 3, &mut output).unwrap();
        for (a, b) in expected.iter().zip(output.iter()) {
            if a.is_nan() {
                assert!(b.is_nan());
            } else {
                assert_relative_eq!(*a, *b, epsilon = 1e-15);
            }
        }
    }

    #[test]
    fn test_ma_dispatches() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let sma_direct = sma(&input, 3).unwrap();
        let sma_via_ma = ma(&input, 3, MaType::Sma).unwrap();
        for i in 0..input.len() {
            if sma_direct[i].is_nan() {
                assert!(sma_via_ma[i].is_nan());
            } else {
                assert_relative_eq!(sma_direct[i], sma_via_ma[i], epsilon = 1e-10);
            }
        }
    }

    #[test]
    fn test_ma_all_types() {
        let input: Vec<f64> = (1..=50).map(|x| x as f64).collect();
        for ma_type in [
            MaType::Sma,
            MaType::Ema,
            MaType::Wma,
            MaType::Dema,
            MaType::Tema,
            MaType::Kama,
            MaType::T3,
            MaType::Trima,
            MaType::Hma,
            MaType::Alma,
            MaType::Vidya,
            MaType::Mama,
            MaType::Frama,
        ] {
            let result = ma(&input, 5, ma_type);
            assert!(result.is_ok(), "ma({:?}) failed", ma_type);
        }
    }

    #[test]
    fn test_trima() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = trima(&input, 5).unwrap();
        assert!(result[0].is_nan());
        assert!(result[3].is_nan());
        assert!(!result[4].is_nan());
        assert!(result[4] > 0.0);
    }

    #[test]
    fn test_trima_period_1() {
        let input = vec![1.0, 2.0, 3.0];
        let result = trima(&input, 1).unwrap();
        assert_relative_eq!(result[0], 1.0, epsilon = 1e-10);
        assert_relative_eq!(result[1], 2.0, epsilon = 1e-10);
    }

    #[test]
    fn test_mavp() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let periods = vec![3.0, 3.0, 3.0, 3.0, 5.0, 5.0, 5.0, 5.0, 5.0, 3.0];
        let result = mavp(&input, &periods, 2, 10).unwrap();
        assert!(result[0].is_nan());
        assert!(!result[2].is_nan());
        assert_relative_eq!(result[2], 2.0, epsilon = 1e-10);
    }

    #[test]
    fn test_sarext() {
        let high = vec![10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0];
        let low = vec![9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
        let result = sarext(&high, &low, 0.0, 0.0, 0.02, 0.02, 0.2, 0.02, 0.02, 0.2).unwrap();
        assert_eq!(result.sar.len(), 7);
        assert!(!result.sar[0].is_nan());
    }

    #[test]
    fn test_sarext_negative_start() {
        let high = vec![10.0, 9.0, 8.0, 7.0, 6.0];
        let low = vec![9.0, 8.0, 7.0, 6.0, 5.0];
        let result = sarext(&high, &low, -1.0, 0.0, 0.02, 0.02, 0.2, 0.02, 0.02, 0.2).unwrap();
        assert!(result.sar[0] < 0.0);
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
    fn hma_compact_output_matches_materialized_composition() {
        let input = (0..512)
            .map(|i| 100.0 + (i as f64 * 0.017).sin() * 5.0 + i as f64 * 0.001)
            .collect::<Vec<_>>();
        for period in [2, 3, 4, 5, 10, 20, 64] {
            let actual = hma(&input, period).unwrap();
            let half = moving_avg::wma(&input, period / 2).unwrap();
            let full = moving_avg::wma(&input, period).unwrap();
            let difference = (period - 1..input.len())
                .map(|i| 2.0 * half[i] - full[i])
                .collect::<Vec<_>>();
            let inner =
                moving_avg::wma(&difference, (period as f64).sqrt().round() as usize).unwrap();
            let start = period - 1 + (period as f64).sqrt().round() as usize - 1;
            for i in 0..input.len() {
                if i < start {
                    assert!(actual[i].is_nan(), "period={period}, i={i}");
                } else {
                    assert!(
                        (actual[i] - inner[i - (period - 1)]).abs() <= 1e-10,
                        "period={period}, i={i}, actual={}, expected={}",
                        actual[i],
                        inner[i - (period - 1)]
                    );
                }
            }
        }
    }

    #[test]
    fn test_hma_invalid_period() {
        assert!(hma(&[1.0, 2.0, 3.0], 1).is_err());
        assert!(hma(&[], 4).is_err());
    }

    #[test]
    fn test_alma() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = alma(&input, 3, 0.85, 6.0).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(!result[2].is_nan());
        assert!(result[2] > 1.0 && result[2] < 5.0);
    }

    #[test]
    fn test_alma_invalid_sigma() {
        assert!(alma(&[1.0, 2.0, 3.0], 3, 0.85, 0.0).is_err());
        assert!(alma(&[1.0, 2.0, 3.0], 3, 0.85, -1.0).is_err());
    }

    #[test]
    fn test_vidya() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = vidya(&input, 3, 5).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(result[3].is_nan());
        assert!(!result[4].is_nan());
        assert!(result[9] > result[4]);
    }

    #[test]
    fn test_vidya_invalid_params() {
        assert!(vidya(&[1.0, 2.0], 0, 5).is_err());
        assert!(vidya(&[1.0, 2.0], 3, 0).is_err());
    }

    #[test]
    fn test_frama() {
        let input: Vec<f64> = (1..=20).map(|x| x as f64).collect();
        let result = frama(&input, 4).unwrap();
        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert!(result[2].is_nan());
        assert!(!result[3].is_nan());
        assert!(result[19] > result[3]);
    }

    #[test]
    fn test_frama_invalid_period() {
        assert!(frama(&[1.0, 2.0, 3.0], 3).is_err());
        assert!(frama(&[1.0, 2.0, 3.0], 2).is_err());
    }
}

// ============================================================================
// Jurik Moving Average (JMA)
// ============================================================================

/// Jurik Moving Average (JMA)
///
/// A low-lag, low-noise adaptive moving average using a three-stage
/// filtering architecture with Jurik's adaptive smoothing algorithm.
///
/// # Arguments
/// * `input` - Input price series
/// * `period` - Smoothing period (typically 7-30)
/// * `phase` - Phase shift (-100 to 100, 0 = neutral)
/// * `power` - Damping power (typically 2, range 1-5)
///
/// # Returns
/// JMA values. First value is set to input\[0\], subsequent values converge.
pub fn jma(input: &[f64], period: usize, phase: f64, power: f64) -> Result<Array1<f64>> {
    if period < 1 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 1".to_string(),
        });
    }
    validate_input(input.len(), 1)?;

    let len = input.len();
    let mut output = vec![f64::NAN; len];

    // Phase calculation
    let phase_ratio = if phase < -100.0 {
        0.5
    } else if phase > 100.0 {
        2.5
    } else {
        phase / 100.0 + 1.5
    };

    // Beta calculation from period
    let beta = 0.45 * (period as f64 - 1.0) / (0.45 * (period as f64 - 1.0) + 2.0);
    let alpha = beta.powf(power);

    // Initialize filter states
    let mut e0 = 0.0_f64;
    let mut e1 = 0.0_f64;
    let mut e2 = 0.0_f64;
    let mut jma_val = input[0];
    output[0] = jma_val;

    for i in 1..len {
        // Three-stage adaptive EMA filter
        e0 = (1.0 - alpha) * input[i] + alpha * e0;
        e1 = (input[i] - e0) * (1.0 - beta) + beta * e1;
        e2 = (e0 + phase_ratio * e1 - jma_val) * (1.0 - alpha).powi(2) + alpha.powi(2) * e2;
        jma_val += e2;
        output[i] = jma_val;
    }

    Ok(Array1::from_vec(output))
}

#[cfg(test)]
mod jma_tests {
    use super::*;

    #[test]
    fn test_jma_basic() {
        let data: Vec<f64> = (0..50)
            .map(|i| 100.0 + (i as f64 * 0.2).sin() * 5.0)
            .collect();
        let result = jma(&data, 7, 0.0, 2.0).unwrap();
        assert_eq!(result.len(), 50);
        assert!((result[0] - data[0]).abs() < 1e-10);
        for i in 1..50 {
            assert!(result[i].is_finite(), "NaN at index {i}");
        }
    }

    #[test]
    fn test_jma_smoothing() {
        // JMA should be smoother than raw input
        let data: Vec<f64> = (0..100)
            .map(|i| 100.0 + (i as f64 * 0.5).sin() * 10.0 + (i as f64 * 3.7).sin() * 2.0)
            .collect();
        let result = jma(&data, 14, 0.0, 2.0).unwrap();

        let input_roughness: f64 = data.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        let jma_roughness: f64 = result
            .as_slice()
            .unwrap()
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .sum();
        assert!(jma_roughness < input_roughness, "JMA should be smoother");
    }

    #[test]
    fn test_jma_phase_effect() {
        let data: Vec<f64> = (0..50).map(|i| 100.0 + i as f64).collect();
        let lead = jma(&data, 10, 100.0, 2.0).unwrap();
        let lag = jma(&data, 10, -100.0, 2.0).unwrap();
        // With positive phase, JMA should track faster (closer to input at end)
        let lead_err = (lead[49] - data[49]).abs();
        let lag_err = (lag[49] - data[49]).abs();
        assert!(lead_err < lag_err, "Positive phase should reduce lag");
    }

    #[test]
    fn test_jma_invalid() {
        assert!(jma(&[1.0, 2.0], 0, 0.0, 2.0).is_err());
    }

    #[test]
    fn test_jma_single_value() {
        let result = jma(&[42.0], 7, 0.0, 2.0).unwrap();
        assert_eq!(result.len(), 1);
        assert!((result[0] - 42.0).abs() < 1e-10);
    }
}

// ============================================================================
// Kaufman Efficiency Ratio
// ============================================================================

/// Kaufman Efficiency Ratio (效率比率)
///
/// ER = |Price Change over period| / Sum(|Daily Changes|) over period.
/// Values range from 0 (choppy/noisy) to 1 (perfectly trending).
///
/// # Arguments
/// * `input` - Price series
/// * `period` - Lookback period
///
/// # Returns
/// Efficiency Ratio values. First `period` values are NaN.
pub fn efficiency_ratio(input: &[f64], period: usize) -> Result<Array1<f64>> {
    if period < 1 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "at least 1".to_string(),
        });
    }
    validate_input(input.len(), period + 1)?;

    let len = input.len();
    let mut output = crate::utils::uninit_output(len);
    output[..period].fill(f64::NAN);

    let mut vol_sum = 0.0;
    for j in 1..=period {
        vol_sum += (input[j] - input[j - 1]).abs();
    }

    for i in period..len {
        let direction = (input[i] - input[i - period]).abs();
        output[i] = if vol_sum > crate::utils::TA_IS_ZERO_BANDWIDTH {
            direction / vol_sum
        } else {
            0.0
        };
        if i + 1 < len {
            vol_sum +=
                (input[i + 1] - input[i]).abs() - (input[i - period + 1] - input[i - period]).abs();
        }
    }

    Ok(Array1::from_vec(output))
}

#[cfg(test)]
mod efficiency_ratio_tests {
    use super::*;

    #[test]
    fn test_er_trending() {
        // Perfectly trending data: ER should be ~1.0
        let data: Vec<f64> = (0..20).map(|i| 100.0 + i as f64).collect();
        let result = efficiency_ratio(&data, 10).unwrap();
        assert_eq!(result.len(), 20);
        for i in 10..20 {
            assert!(
                (result[i] - 1.0).abs() < 1e-10,
                "Expected ~1.0 at {i}, got {}",
                result[i]
            );
        }
    }

    #[test]
    fn test_er_choppy() {
        // Choppy data: ER should be close to 0
        let data = vec![
            100.0, 101.0, 100.0, 101.0, 100.0, 101.0, 100.0, 101.0, 100.0, 101.0, 100.0,
        ];
        let result = efficiency_ratio(&data, 10).unwrap();
        assert!(
            result[10] < 0.2,
            "Expected choppy ER near 0, got {}",
            result[10]
        );
    }

    #[test]
    fn test_er_warmup() {
        let data: Vec<f64> = (0..15).map(|i| 100.0 + i as f64).collect();
        let result = efficiency_ratio(&data, 10).unwrap();
        for i in 0..10 {
            assert!(result[i].is_nan());
        }
        for i in 10..15 {
            assert!(result[i].is_finite());
        }
    }

    #[test]
    fn test_er_invalid() {
        assert!(efficiency_ratio(&[1.0, 2.0], 0).is_err());
        assert!(efficiency_ratio(&[1.0, 2.0], 5).is_err());
    }
}
