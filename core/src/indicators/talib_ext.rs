//! TA-Lib 0.8 profile indicators whose names or contracts are distinct from
//! the existing formula-oriented indicators.
//!
//! These functions deliberately keep TA-Lib's input/output shape and warm-up
//! rules.  They are used by the cross-language profile dispatcher as well as
//! the Rust API; formula-system aliases must not silently change their meaning.

use crate::error::{Result, TaError};
use crate::math::moving_avg::{ema, sma};
use crate::utils::{init_output, validate_input, validate_param};
use ndarray::Array1;

#[derive(Debug, Clone)]
pub struct EriResult {
    pub bullpower: Array1<f64>,
    pub bearpower: Array1<f64>,
}
#[derive(Debug, Clone)]
pub struct FractalResult {
    pub swinghigh: Array1<f64>,
    pub swinglow: Array1<f64>,
}
#[derive(Debug, Clone)]
pub struct KcResult {
    pub upperband: Array1<f64>,
    pub middleband: Array1<f64>,
    pub lowerband: Array1<f64>,
}
#[derive(Debug, Clone)]
pub struct KdjResult {
    pub k: Array1<f64>,
    pub d: Array1<f64>,
    pub j: Array1<f64>,
}
#[derive(Debug, Clone)]
pub struct SmiResult {
    pub smi: Array1<f64>,
    pub smisignal: Array1<f64>,
}

fn same_len(name: &str, xs: &[&[f64]]) -> Result<usize> {
    let len = xs.first().map(|x| x.len()).unwrap_or(0);
    if xs.iter().any(|x| x.len() != len) {
        return Err(TaError::InvalidParameter {
            name: name.to_string(),
            constraint: "all inputs must have the same length".to_string(),
        });
    }
    Ok(len)
}

fn period(name: &str, value: usize, min: usize) -> Result<()> {
    validate_param(name, &format!("at least {min}"), || value >= min)
}

#[cfg(test)]
fn rolling_sum(input: &[f64], p: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; input.len()];
    let mut sum = 0.0;
    for i in 0..input.len() {
        sum += input[i];
        if i >= p {
            sum -= input[i - p];
        }
        if i + 1 >= p {
            out[i] = sum;
        }
    }
    out
}

/// Windowed high/low extrema for the TA-Lib profile.
///
/// Delegates to the shared fused kernel rather than folding each window, which
/// is what used to cost `O(window)` per bar in KDJ and SMI. Both strategies the
/// kernel picks between are NaN-transparent, so a missing bar never poisons the
/// extrema and never blocks the bars behind it. The warm-up slots stay `NaN`
/// because the kernel only visits fully populated windows.
///
/// This hidden public wrapper exists so the release benchmark example can use
/// the identical extrema implementation in its pre-optimization reference.
/// It is not a stable public API.
#[doc(hidden)]
pub fn rolling_minmax(high: &[f64], low: &[f64], p: usize) -> (Vec<f64>, Vec<f64>) {
    let mut hi = vec![f64::NAN; high.len()];
    let mut lo = vec![f64::NAN; low.len()];
    crate::math::statistics::rolling_minmax_visit(high, low, p, |i, highest, lowest| {
        hi[i] = highest;
        lo[i] = lowest;
    });
    (hi, lo)
}

/// Wilder/RMA used by the TA-Lib profile (SMA seed, alpha = 1 / period).
pub fn rma_profile(input: &[f64], p: usize) -> Result<Array1<f64>> {
    let mut out = crate::utils::uninit_output(input.len());
    rma_profile_into(input, p, &mut out)?;
    Ok(Array1::from_vec(out))
}

/// Compute the TA-Lib-profile Wilder average directly into caller-owned output.
pub fn rma_profile_into(input: &[f64], p: usize, output: &mut [f64]) -> Result<()> {
    period("timeperiod", p, 1)?;
    validate_input(input.len(), p)?;
    if output.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    output[..p - 1].fill(f64::NAN);
    let mut value = input[..p].iter().sum::<f64>() / p as f64;
    output[p - 1] = value;
    let inv = 1.0 / p as f64;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("fma") {
        unsafe { rma_profile_steady_fma(input, output, p, value, inv, 1.0 - inv) };
        return Ok(());
    }

    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let mut index = p;
    while index < input.len() {
        unsafe {
            let sample = *input_ptr.add(index);
            value += (sample - value) * inv;
            *output_ptr.add(index) = value;
        }
        index += 1;
    }
    Ok(())
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn rma_profile_steady_fma(
    input: &[f64],
    output: &mut [f64],
    start: usize,
    mut value: f64,
    inverse_period: f64,
    decay: f64,
) {
    let input_ptr = input.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let mut index = start;
    while index < input.len() {
        unsafe {
            let sample = *input_ptr.add(index);
            // `decay * previous + inverse_period * sample` is algebraically
            // Wilder's update. It removes the dependent subtraction before the
            // FMA and lets the input scaling overlap the prior recurrence.
            value = value.mul_add(decay, sample * inverse_period);
            *output_ptr.add(index) = value;
        }
        index += 1;
    }
}

#[cfg(test)]
mod rma_profile_into_tests {
    use super::{rma_profile, rma_profile_into};

    #[test]
    fn caller_owned_output_matches_allocating_profile() {
        let input = (0..257)
            .map(|index| 50.0 + (index as f64 * 0.037).sin() * 3.0)
            .collect::<Vec<_>>();
        for period in [1, 2, 14, 30, 64] {
            let expected = rma_profile(&input, period).unwrap();
            let mut actual = vec![0.0; input.len()];
            rma_profile_into(&input, period, &mut actual).unwrap();
            for (index, (&actual, &expected)) in actual.iter().zip(expected.iter()).enumerate() {
                if expected.is_nan() {
                    assert!(actual.is_nan(), "period={period}, index={index}");
                } else {
                    assert_eq!(actual, expected, "period={period}, index={index}");
                }
            }
        }
    }
}

pub fn ac(
    high: &[f64],
    low: &[f64],
    fast: usize,
    slow: usize,
    signal: usize,
) -> Result<Array1<f64>> {
    let len = same_len("high, low", &[high, low])?;
    period("fastperiod", fast, 2)?;
    period("slowperiod", slow, 2)?;
    period("signalperiod", signal, 2)?;
    let window = slow.max(fast);
    let required = window
        .checked_add(signal - 1)
        .ok_or(TaError::InvalidParameter {
            name: "periods".to_string(),
            constraint: "combined lookback must fit in usize".to_string(),
        })?;
    validate_input(len, required)?;
    let lookback = required - 1;

    macro_rules! ac_compute {
        ($fast:expr, $slow:expr, $signal:expr, $lookback:expr) => {{
            let fast = $fast;
            let slow = $slow;
            let signal = $signal;
            let lookback = $lookback;
            let window = slow.max(fast);

            // Fuse AO and its signal SMA into one pass instead of materializing median
            // prices, two rolling sums, the AO series, and repeatedly summing its
            // signal windows.
            let osc_start = window - 1;
            let inv_fast = 1.0 / fast as f64;
            let inv_slow = 1.0 / slow as f64;
            let inv_signal = 1.0 / signal as f64;
            let mut fast_sum = 0.0;
            let mut slow_sum = 0.0;
            let trailing_fast = osc_start - (fast - 1);
            let trailing_slow = osc_start - (slow - 1);
            // Keep the median prices for both outgoing windows. Recomputing the
            // midpoint from high/low for the fast and slow windows on every row makes
            // this fused kernel perform three midpoint calculations per sample.
            const STACK_MEDIAN_RING: usize = 64;
            let mut local_median_ring = [0.0; STACK_MEDIAN_RING];
            let mut heap_median_ring = if window > STACK_MEDIAN_RING {
                vec![0.0; window]
            } else {
                Vec::new()
            };
            let median_ring = if window <= STACK_MEDIAN_RING {
                &mut local_median_ring[..window]
            } else {
                heap_median_ring.as_mut_slice()
            };
            for i in 0..osc_start {
                let median = (high[i] + low[i]) / 2.0;
                median_ring[i] = median;
                if i >= trailing_fast {
                    fast_sum += median;
                }
                if i >= trailing_slow {
                    slow_sum += median;
                }
            }

            let mut out = Vec::with_capacity(len);
            out.resize(lookback, f64::NAN);
            let out_spare = out.spare_capacity_mut();
            let mut local_osc_ring = [0.0; 32];
            let mut heap_osc_ring = if signal > local_osc_ring.len() {
                vec![0.0; signal]
            } else {
                Vec::new()
            };
            let osc_ring = if signal <= local_osc_ring.len() {
                &mut local_osc_ring[..signal]
            } else {
                heap_osc_ring.as_mut_slice()
            };
            let mut osc_ring_index = 0;
            let mut signal_sum = 0.0;
            let mut trailing_fast_slot = trailing_fast;
            let mut trailing_slow_slot = trailing_slow;
            let mut median_write_index = osc_start;
            for i in osc_start..len {
                let median = (high[i] + low[i]) / 2.0;
                fast_sum += median;
                slow_sum += median;
                let oscillator = fast_sum * inv_fast - slow_sum * inv_slow;

                fast_sum -= median_ring[trailing_fast_slot];
                slow_sum -= median_ring[trailing_slow_slot];
                median_ring[median_write_index] = median;
                trailing_fast_slot += 1;
                if trailing_fast_slot == window {
                    trailing_fast_slot = 0;
                }
                trailing_slow_slot += 1;
                if trailing_slow_slot == window {
                    trailing_slow_slot = 0;
                }
                median_write_index += 1;
                if median_write_index == window {
                    median_write_index = 0;
                }

                osc_ring[osc_ring_index] = oscillator;
                signal_sum += oscillator;
                if i >= lookback {
                    out_spare[i - lookback].write(oscillator - signal_sum * inv_signal);
                    osc_ring_index += 1;
                    if osc_ring_index == signal {
                        osc_ring_index = 0;
                    }
                    signal_sum -= osc_ring[osc_ring_index];
                } else {
                    osc_ring_index += 1;
                    if osc_ring_index == signal {
                        osc_ring_index = 0;
                    }
                }
            }
            // Warm-up and calculated output slots are all initialized at this point.
            unsafe { out.set_len(len) };
            Ok(Array1::from_vec(out))
        }};
    }

    if (fast, slow, signal) == (5, 34, 5) {
        ac_compute!(5usize, 34usize, 5usize, 37usize)
    } else {
        ac_compute!(fast, slow, signal, lookback)
    }
}

pub fn adr(high: &[f64], low: &[f64], p: usize) -> Result<Array1<f64>> {
    let len = same_len("high, low", &[high, low])?;
    period("timeperiod", p, 1)?;
    validate_input(len, p)?;

    // Fuse range generation, rolling accumulation, and averaging. The former
    // materialized both a full range vector and rolling-sum output before
    // collecting a third result vector. Only the warm-up prefix is undefined;
    // avoid clearing the full output first.
    let mut out = crate::utils::uninit_output(len);
    out[..p - 1].fill(f64::NAN);
    let mut sum = high[0] - low[0];
    for i in 1..p {
        sum += high[i] - low[i];
    }
    out[p - 1] = sum / p as f64;

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    let mut next_index = p;
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    let next_index = p;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if p == 14 && len >= 16_384 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 is detected above; the helper handles complete
        // four-row chunks and returns the scalar tail position and sum.
        (next_index, sum) = unsafe { adr_14_avx2(high, low, &mut out, sum) };
    }

    for i in next_index..len {
        sum += high[i] - low[i];
        sum -= high[i - p] - low[i - p];
        out[i] = sum / p as f64;
    }
    Ok(Array1::from_vec(out))
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn adr_14_avx2(high: &[f64], low: &[f64], output: &mut [f64], mut sum: f64) -> (usize, f64) {
    use core::arch::x86_64::*;

    let len = high.len();
    let mut index = 14usize;
    let divisor = _mm256_set1_pd(14.0);
    while index + 4 <= len {
        // Each lane is one incoming range minus its value leaving the 14-row
        // window. A two-step AVX2 prefix scan reconstructs four rolling sums.
        let incoming = unsafe {
            _mm256_sub_pd(
                _mm256_loadu_pd(high.as_ptr().add(index)),
                _mm256_loadu_pd(low.as_ptr().add(index)),
            )
        };
        let outgoing = unsafe {
            _mm256_sub_pd(
                _mm256_loadu_pd(high.as_ptr().add(index - 14)),
                _mm256_loadu_pd(low.as_ptr().add(index - 14)),
            )
        };
        let delta = _mm256_sub_pd(incoming, outgoing);
        let zero = _mm256_setzero_pd();
        let previous_lane = _mm256_blend_pd(zero, _mm256_permute4x64_pd(delta, 0x90), 0b1110);
        let partial = _mm256_add_pd(delta, previous_lane);
        let previous_pair = _mm256_blend_pd(zero, _mm256_permute4x64_pd(partial, 0x40), 0b1100);
        let rolling_sums =
            _mm256_add_pd(_mm256_add_pd(partial, previous_pair), _mm256_set1_pd(sum));
        let averages = _mm256_div_pd(rolling_sums, divisor);
        // SAFETY: four complete input and output rows remain in this chunk.
        unsafe { _mm256_storeu_pd(output.as_mut_ptr().add(index), averages) };
        let last_lane = _mm256_permute4x64_pd(rolling_sums, 0xff);
        sum = _mm_cvtsd_f64(_mm256_castpd256_pd128(last_lane));
        index += 4;
    }
    (index, sum)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn cmou_14_avx2(
    close: &[f64],
    output: &mut [core::mem::MaybeUninit<f64>],
    mut total_change: f64,
) -> bool {
    use core::arch::x86_64::*;

    let len = close.len();
    let mut index = 14usize;
    let scale = _mm256_set1_pd(100.0);
    let zero = _mm256_setzero_pd();
    let sign_mask = _mm256_set1_pd(-0.0);
    let max_finite = _mm256_set1_pd(f64::MAX);
    let first_numerator = close[index] - close[index - 14];
    if !first_numerator.is_finite() {
        return false;
    }
    output[0].write(100.0 * first_numerator / total_change);

    // Advance four adjacent rolling windows at a time. Each lane contains the
    // entering absolute change minus the leaving absolute change; the prefix
    // scan reconstructs the four denominators from the previous window sum.
    while index + 4 < len {
        let incoming = unsafe {
            _mm256_sub_pd(
                _mm256_loadu_pd(close.as_ptr().add(index + 1)),
                _mm256_loadu_pd(close.as_ptr().add(index)),
            )
        };
        let outgoing = unsafe {
            _mm256_sub_pd(
                _mm256_loadu_pd(close.as_ptr().add(index + 1 - 14)),
                _mm256_loadu_pd(close.as_ptr().add(index - 14)),
            )
        };
        let incoming_abs = _mm256_andnot_pd(sign_mask, incoming);
        let outgoing_abs = _mm256_andnot_pd(sign_mask, outgoing);
        let finite_incoming = _mm256_cmp_pd(incoming_abs, max_finite, _CMP_LE_OQ);
        let finite_outgoing = _mm256_cmp_pd(outgoing_abs, max_finite, _CMP_LE_OQ);
        let no_zero_change = _mm256_cmp_pd(incoming, zero, _CMP_NEQ_OQ);
        if _mm256_movemask_pd(finite_incoming) != 0b1111
            || _mm256_movemask_pd(finite_outgoing) != 0b1111
            || _mm256_movemask_pd(no_zero_change) != 0b1111
        {
            return false;
        }

        let delta = _mm256_sub_pd(incoming_abs, outgoing_abs);
        let previous_lane = _mm256_blend_pd(zero, _mm256_permute4x64_pd(delta, 0x90), 0b1110);
        let partial = _mm256_add_pd(delta, previous_lane);
        let previous_pair = _mm256_blend_pd(zero, _mm256_permute4x64_pd(partial, 0x40), 0b1100);
        let rolling_sums = _mm256_add_pd(
            _mm256_add_pd(partial, previous_pair),
            _mm256_set1_pd(total_change),
        );
        let current = unsafe { _mm256_loadu_pd(close.as_ptr().add(index + 1)) };
        let lagged = unsafe { _mm256_loadu_pd(close.as_ptr().add(index + 1 - 14)) };
        let numerator = _mm256_mul_pd(_mm256_sub_pd(current, lagged), scale);
        let values = _mm256_div_pd(numerator, rolling_sums);
        let finite_values =
            _mm256_cmp_pd(_mm256_andnot_pd(sign_mask, values), max_finite, _CMP_LE_OQ);
        if _mm256_movemask_pd(finite_values) != 0b1111 {
            return false;
        }

        // SAFETY: output has one spare slot for every input row after the
        // initialized warm-up prefix; this store writes four complete slots.
        unsafe {
            _mm256_storeu_pd(
                output.as_mut_ptr().add(index + 1 - 14).cast::<f64>(),
                values,
            )
        };
        let last_lane = _mm256_permute4x64_pd(rolling_sums, 0xff);
        total_change = _mm_cvtsd_f64(_mm256_castpd256_pd128(last_lane));
        index += 4;
    }

    for current_index in index + 1..len {
        let new_change = close[current_index] - close[current_index - 1];
        let old_change = close[current_index - 14] - close[current_index - 15];
        if !new_change.is_finite() || !old_change.is_finite() || new_change == 0.0 {
            return false;
        }
        total_change -= old_change.abs();
        total_change += new_change.abs();
        let numerator = close[current_index] - close[current_index - 14];
        if !numerator.is_finite() || !total_change.is_finite() || total_change <= 0.0 {
            return false;
        }
        output[current_index - 14].write(100.0 * numerator / total_change);
    }
    true
}

pub fn cmou(close: &[f64], p: usize) -> Result<Array1<f64>> {
    period("timeperiod", p, 2)?;
    validate_input(close.len(), p + 1)?;
    // Only the warm-up prefix is undefined. Avoid initializing the full output
    // to NaN only to overwrite every element after the lookback.
    let mut out = Vec::with_capacity(close.len());
    out.resize(p, f64::NAN);
    let mut total_change = 0.0;
    let mut null_run = 0;
    for j in 1..=p {
        let change = close[j] - close[j - 1];
        if !change.is_finite() {
            return cmou_reference(close, p);
        }
        total_change += change.abs();
        if change == 0.0 {
            null_run += 1;
        } else {
            null_run = 0;
        }
    }
    let mut previous = close[p];
    let mut trailing = close[0];
    let mut trailing_index = 1;
    if null_run >= p {
        total_change = 0.0;
    }
    if !total_change.is_finite() {
        return cmou_reference(close, p);
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if p == 14
        && close.len() >= 16_384
        && null_run == 0
        && total_change > 0.0
        && std::is_x86_feature_detected!("avx2")
    {
        let completed = {
            let spare = out.spare_capacity_mut();
            // SAFETY: AVX2 is detected above; the helper writes only the
            // `close.len() - p` reserved slots and rejects exceptional data.
            unsafe { cmou_14_avx2(close, spare, total_change) }
        };
        if completed {
            // SAFETY: warm-up and every output slot were initialized.
            unsafe { out.set_len(close.len()) };
            return Ok(Array1::from_vec(out));
        }
        return cmou_reference(close, p);
    }

    let spare = out.spare_capacity_mut();
    for (i, out_slot) in (p..close.len()).zip(spare.iter_mut()) {
        out_slot.write(if total_change > 0.0 {
            100.0 * (close[i] - close[i - p]) / total_change
        } else {
            0.0
        });
        if i + 1 < close.len() {
            let trailing_price = close[trailing_index];
            let old = trailing_price - trailing;
            trailing = trailing_price;
            trailing_index += 1;
            total_change -= old.abs();

            let current = close[i + 1];
            let new = current - previous;
            previous = current;
            total_change += new.abs();
            if new == 0.0 {
                null_run += 1;
            } else {
                null_run = 0;
            }
            if null_run >= p {
                null_run = p;
                total_change = 0.0;
            }
            if !total_change.is_finite() {
                return cmou_reference(close, p);
            }
        }
    }
    // The warm-up prefix and every spare slot for the remaining output range
    // have been initialized before extending the Vec's visible length.
    unsafe { out.set_len(close.len()) };
    Ok(Array1::from_vec(out))
}

fn cmou_reference(close: &[f64], p: usize) -> Result<Array1<f64>> {
    let mut out = Vec::with_capacity(close.len());
    out.resize(p, f64::NAN);
    for i in p..close.len() {
        let mut up = 0.0;
        let mut down = 0.0;
        for j in i - p + 1..=i {
            let change = close[j] - close[j - 1];
            if change > 0.0 {
                up += change;
            } else {
                down -= change;
            }
        }
        let den = up + down;
        out.push(if den == 0.0 {
            0.0
        } else {
            100.0 * (up - down) / den
        });
    }
    Ok(Array1::from_vec(out))
}

#[inline]
fn cvi_fused(high: &[f64], low: &[f64], period: usize, roc_period: usize) -> Result<Array1<f64>> {
    let mut seed_sum = 0.0;
    for i in 0..period {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {i}"),
            });
        }
        seed_sum += range;
    }
    // The seed is short (10 rows for the default CVI call); accumulate it in
    // place instead of allocating a temporary range vector for a SIMD sum.
    let average = seed_sum / period as f64;
    let alpha = 2.0 / (period as f64 + 1.0);

    #[cfg(target_arch = "x86_64")]
    let use_fma = std::is_x86_feature_detected!("avx512f")
        || (std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma"));
    #[cfg(not(target_arch = "x86_64"))]
    let use_fma = false;

    if use_fma {
        cvi_fused_with_fma::<true>(high, low, period, roc_period, average, alpha)
    } else {
        cvi_fused_with_fma::<false>(high, low, period, roc_period, average, alpha)
    }
}

#[inline]
fn cvi_fused_with_fma<const USE_FMA: bool>(
    high: &[f64],
    low: &[f64],
    period: usize,
    roc_period: usize,
    mut average: f64,
    alpha: f64,
) -> Result<Array1<f64>> {
    let len = high.len();
    const STACK_ROC_PERIOD: usize = 32;
    let mut heap_ring;
    let mut stack_ring = [0.0; STACK_ROC_PERIOD];
    let average_ring = if roc_period <= STACK_ROC_PERIOD {
        &mut stack_ring[..roc_period]
    } else {
        heap_ring = vec![0.0; roc_period];
        &mut heap_ring[..]
    };
    let average_ring_ptr = average_ring.as_mut_ptr();
    // SAFETY: `roc_period >= 1` is validated by `cvi` before this helper.
    unsafe { average_ring_ptr.write(average) };
    let mut ring_head = 0usize;
    let first_output = period - 1 + roc_period;

    let mut output = Vec::<std::mem::MaybeUninit<f64>>::with_capacity(len);
    // SAFETY: MaybeUninit permits uninitialized elements; the prefix is filled
    // here and every later output slot is written in the recurrence below.
    unsafe { output.set_len(len) };
    for slot in &mut output[..first_output] {
        slot.write(f64::NAN);
    }

    // Fill the lag ring once before the first ROC output. Keeping warm-up out
    // of the steady loop removes the per-row ring-length test and modulo.
    for i in period..first_output {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {i}"),
            });
        }
        average = if USE_FMA {
            (range - average).mul_add(alpha, average)
        } else {
            (range - average) * alpha + average
        };
        // SAFETY: warm-up indexes exactly 1..roc_period, filling the ring
        // entries that the steady-state loop reads before they are replaced.
        unsafe { average_ring_ptr.add(i - period + 1).write(average) };
    }

    debug_assert_eq!(average_ring.len(), roc_period);
    for i in first_output..len {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {i}"),
            });
        }
        average = if USE_FMA {
            (range - average).mul_add(alpha, average)
        } else {
            (range - average) * alpha + average
        };
        // `ring_head` starts at zero and wraps at `roc_period`, so both raw
        // accesses are within the ring. Avoid a pair of repeated slice bounds
        // checks in the per-bar CVI loop.
        let previous = unsafe { *average_ring_ptr.add(ring_head) };
        output[i].write(if previous == 0.0 {
            0.0
        } else {
            100.0 * (average - previous) / previous
        });
        unsafe { average_ring_ptr.add(ring_head).write(average) };
        ring_head += 1;
        if ring_head == roc_period {
            ring_head = 0;
        }
    }

    let mut output = std::mem::ManuallyDrop::new(output);
    let ptr = output.as_mut_ptr().cast::<f64>();
    let len = output.len();
    let capacity = output.capacity();
    // SAFETY: every element has been written before changing the element type.
    Ok(Array1::from_vec(unsafe {
        Vec::from_raw_parts(ptr, len, capacity)
    }))
}

/// AVX2 four-row prefix scan for the common 10/10 CVI configuration.
///
/// EMA is a recurrence, but four successive states can be computed as a
/// weighted prefix sum. The ring-buffer ROC remains ordered and scalar so its
/// warm-up and zero-denominator behavior stay identical to the reference.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn cvi_fused_avx2_default<const USE_FMA: bool>(
    high: &[f64],
    low: &[f64],
) -> Result<Array1<f64>> {
    use core::arch::x86_64::*;

    const PERIOD: usize = 10;
    const ROC_PERIOD: usize = 10;
    let len = high.len();
    let mut seed_sum = 0.0;
    for i in 0..PERIOD {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return cvi_fused(high, low, PERIOD, ROC_PERIOD);
        }
        seed_sum += range;
    }

    let mut average = seed_sum / PERIOD as f64;
    let alpha = 2.0 / (PERIOD as f64 + 1.0);
    let beta = 1.0 - alpha;
    let beta2 = beta * beta;
    let mut average_ring = [0.0; ROC_PERIOD];
    average_ring[0] = average;
    let first_output = PERIOD - 1 + ROC_PERIOD;
    for i in PERIOD..first_output {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return cvi_fused(high, low, PERIOD, ROC_PERIOD);
        }
        average = if USE_FMA {
            (range - average).mul_add(alpha, average)
        } else {
            (range - average) * alpha + average
        };
        average_ring[i - PERIOD + 1] = average;
    }

    let mut output = crate::utils::uninit_output(len);
    output[..first_output].fill(f64::NAN);
    let mut ring_head = 0usize;
    let alpha_v = _mm256_set1_pd(alpha);
    let beta_v = _mm256_set1_pd(beta);
    let beta2_v = _mm256_set1_pd(beta2);
    let zero = _mm256_setzero_pd();
    let finite_limit = _mm256_set1_pd(f64::INFINITY);
    let mut i = first_output;

    while i + 4 <= len {
        // SAFETY: four complete input rows remain.
        let ranges = unsafe {
            _mm256_sub_pd(
                _mm256_loadu_pd(high.as_ptr().add(i)),
                _mm256_loadu_pd(low.as_ptr().add(i)),
            )
        };
        let absolute = _mm256_andnot_pd(_mm256_set1_pd(-0.0), ranges);
        let finite = _mm256_cmp_pd(absolute, finite_limit, _CMP_LT_OQ);
        if _mm256_movemask_pd(finite) != 0b1111 {
            // Exceptional data is rare; rerun the exact scalar path so it
            // retains the same indexed error and recovery semantics.
            return cvi_fused(high, low, PERIOD, ROC_PERIOD);
        }

        let weighted_ranges = _mm256_mul_pd(ranges, alpha_v);
        let previous_lane =
            _mm256_blend_pd(zero, _mm256_permute4x64_pd(weighted_ranges, 0x90), 0b1110);
        let partial = _mm256_add_pd(weighted_ranges, _mm256_mul_pd(previous_lane, beta_v));
        let previous_pair = _mm256_blend_pd(zero, _mm256_permute4x64_pd(partial, 0x40), 0b1100);
        let carry = _mm256_mul_pd(
            _mm256_set_pd(beta * beta2 * beta, beta * beta2, beta2, beta),
            _mm256_set1_pd(average),
        );
        let averages = _mm256_add_pd(
            _mm256_add_pd(partial, _mm256_mul_pd(previous_pair, beta2_v)),
            carry,
        );
        let mut average_values = [0.0; 4];
        // SAFETY: the stack array has four writable f64 lanes.
        unsafe { _mm256_storeu_pd(average_values.as_mut_ptr(), averages) };
        for (lane, value) in average_values.into_iter().enumerate() {
            let previous = average_ring[ring_head];
            output[i + lane] = if previous == 0.0 {
                0.0
            } else {
                100.0 * (value - previous) / previous
            };
            average_ring[ring_head] = value;
            ring_head += 1;
            if ring_head == ROC_PERIOD {
                ring_head = 0;
            }
        }
        average = average_values[3];
        i += 4;
    }

    while i < len {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return cvi_fused(high, low, PERIOD, ROC_PERIOD);
        }
        average = if USE_FMA {
            (range - average).mul_add(alpha, average)
        } else {
            (range - average) * alpha + average
        };
        let previous = average_ring[ring_head];
        output[i] = if previous == 0.0 {
            0.0
        } else {
            100.0 * (average - previous) / previous
        };
        average_ring[ring_head] = average;
        ring_head += 1;
        if ring_head == ROC_PERIOD {
            ring_head = 0;
        }
        i += 1;
    }

    Ok(Array1::from_vec(output))
}

pub fn cvi(high: &[f64], low: &[f64], p: usize, roc: usize) -> Result<Array1<f64>> {
    let len = same_len("high, low", &[high, low])?;
    period("timeperiod", p, 1)?;
    period("rocperiod", roc, 1)?;
    validate_input(len, p + roc)?;

    // The fused recurrence avoids a range vector and a second full pass. Its
    // ring stays cache-resident through mid-sized inputs; beyond 500K, the
    // mature EMA + ROC kernels benchmark faster and retain the materialized
    // path.
    const FUSED_THRESHOLD: usize = 500_000;
    if len < FUSED_THRESHOLD || (p == 10 && roc == 10) {
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        // The AVX2 prefix scan is beneficial from 512 rows for the common 10/10 case.
        if p == 10 && roc == 10 && len >= 512 && std::is_x86_feature_detected!("avx2") {
            if std::is_x86_feature_detected!("fma") {
                // SAFETY: runtime checks above establish AVX2 and FMA support;
                // lengths and equal axes have already been validated.
                return unsafe { cvi_fused_avx2_default::<true>(high, low) };
            }
            // SAFETY: runtime check above establishes AVX2 support.
            return unsafe { cvi_fused_avx2_default::<false>(high, low) };
        }
        return cvi_fused(high, low, p, roc);
    }

    let range: Vec<f64> = high.iter().zip(low).map(|(h, l)| h - l).collect();
    let e = ema(&range, p)?;

    // The ROC loop overwrites every slot after its lookback, so initialize only
    // the warm-up prefix instead of clearing a full output series first.
    let start = p - 1 + roc;
    const UNINIT_OUTPUT_THRESHOLD: usize = 16_384;
    let mut out = if len >= UNINIT_OUTPUT_THRESHOLD {
        crate::utils::uninit_output(len)
    } else {
        init_output(len).into_raw_vec_and_offset().0
    };
    if len >= UNINIT_OUTPUT_THRESHOLD {
        out[..start].fill(f64::NAN);
    }
    for i in start..len {
        let prev = e[i - roc];
        out[i] = if prev == 0.0 {
            0.0
        } else {
            100.0 * (e[i] - prev) / prev
        };
    }
    Ok(Array1::from_vec(out))
}

pub fn efi(close: &[f64], volume: &[f64], p: usize) -> Result<Array1<f64>> {
    let len = same_len("close, volume", &[close, volume])?;
    period("timeperiod", p, 1)?;
    validate_input(len, p + (p > 0) as usize)?;
    let mut out = crate::utils::uninit_output(len);
    out[..p].fill(f64::NAN);
    if p == 1 {
        for i in 1..len {
            out[i] = (close[i] - close[i - 1]) * volume[i];
        }
        return Ok(Array1::from_vec(out));
    }
    let start = p;
    let mut value = (1..=p)
        .map(|i| (close[i] - close[i - 1]) * volume[i])
        .sum::<f64>()
        / p as f64;
    out[start] = value;
    let alpha = 2.0 / (p as f64 + 1.0);
    let steady_start = start + 1;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if len - steady_start >= 256 && std::is_x86_feature_detected!("fma") {
        // SAFETY: runtime detection establishes FMA support; the EMA seed is
        // initialized and the helper writes the remaining output suffix.
        unsafe { efi_steady_fma(close, volume, &mut out, steady_start, value, alpha) };
        return Ok(Array1::from_vec(out));
    }
    for i in steady_start..len {
        let force = (close[i] - close[i - 1]) * volume[i];
        value += (force - value) * alpha;
        out[i] = value;
    }
    Ok(Array1::from_vec(out))
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn efi_steady_fma(
    close: &[f64],
    volume: &[f64],
    output: &mut [f64],
    start: usize,
    mut previous: f64,
    alpha: f64,
) {
    for index in start..close.len() {
        let force = (close[index] - close[index - 1]) * volume[index];
        previous = (force - previous).mul_add(alpha, previous);
        output[index] = previous;
    }
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn eri_steady_fma(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    bull: &mut [f64],
    bear: &mut [f64],
    start: usize,
    mut average: f64,
    alpha: f64,
    decay: f64,
) -> Option<usize> {
    for i in start..close.len() {
        if !close[i].is_finite() {
            return Some(i);
        }
        average = average.mul_add(decay, close[i] * alpha);
        bull[i] = high[i] - average;
        bear[i] = low[i] - average;
    }
    None
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma")]
unsafe fn eri_steady_avx2_fma(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    bull: &mut [f64],
    bear: &mut [f64],
    start: usize,
    mut average: f64,
    alpha: f64,
    decay: f64,
) -> Option<usize> {
    use core::arch::x86_64::*;

    let close_ptr = close.as_ptr();
    let high_ptr = high.as_ptr();
    let low_ptr = low.as_ptr();
    let bull_ptr = bull.as_mut_ptr();
    let bear_ptr = bear.as_mut_ptr();
    let sign = _mm256_set1_pd(-0.0);
    let infinity = _mm256_set1_pd(f64::INFINITY);
    let mut index = start;

    while close.len() - index >= 4 {
        // SAFETY: four elements remain in each equal-length slice.
        let samples = unsafe { _mm256_loadu_pd(close_ptr.add(index)) };
        let absolute = _mm256_andnot_pd(sign, samples);
        let finite = _mm256_cmp_pd(absolute, infinity, _CMP_LT_OQ);
        if _mm256_movemask_pd(finite) != 0b1111 {
            for lane in 0..4 {
                let row = index + lane;
                // SAFETY: this row is within all validated input/output slices.
                let sample = unsafe { *close_ptr.add(row) };
                if !sample.is_finite() {
                    return Some(row);
                }
                average = average.mul_add(decay, sample * alpha);
                // SAFETY: this row is within all validated output slices.
                unsafe {
                    *bull_ptr.add(row) = *high_ptr.add(row) - average;
                    *bear_ptr.add(row) = *low_ptr.add(row) - average;
                }
            }
            index += 4;
            continue;
        }

        let mut sample_values = [0.0; 4];
        let mut averages = [0.0; 4];
        // SAFETY: `sample_values` has four writable f64 slots.
        unsafe { _mm256_storeu_pd(sample_values.as_mut_ptr(), samples) };
        for lane in 0..4 {
            average = average.mul_add(decay, sample_values[lane] * alpha);
            averages[lane] = average;
        }
        // SAFETY: the loads and stores cover four initialized rows.
        unsafe {
            let average_values = _mm256_loadu_pd(averages.as_ptr());
            let high_values = _mm256_loadu_pd(high_ptr.add(index));
            let low_values = _mm256_loadu_pd(low_ptr.add(index));
            _mm256_storeu_pd(
                bull_ptr.add(index),
                _mm256_sub_pd(high_values, average_values),
            );
            _mm256_storeu_pd(
                bear_ptr.add(index),
                _mm256_sub_pd(low_values, average_values),
            );
        }
        index += 4;
    }

    while index < close.len() {
        // SAFETY: `index` is within the validated equal-length slices.
        let sample = unsafe { *close_ptr.add(index) };
        if !sample.is_finite() {
            return Some(index);
        }
        average = average.mul_add(decay, sample * alpha);
        // SAFETY: `index` is within the validated output slices.
        unsafe {
            *bull_ptr.add(index) = *high_ptr.add(index) - average;
            *bear_ptr.add(index) = *low_ptr.add(index) - average;
        }
        index += 1;
    }
    None
}

pub fn eri(high: &[f64], low: &[f64], close: &[f64], p: usize) -> Result<EriResult> {
    let len = same_len("high, low, close", &[high, low, close])?;
    period("timeperiod", p, 1)?;
    validate_input(len, p)?;
    let mut bull = crate::utils::uninit_output(len);
    let mut bear = crate::utils::uninit_output(len);

    // Leading NaNs are valid upstream warm-up values for `ema`; preserve that
    // behavior through the canonical allocator path. For the normal finite
    // path, stream the EMA recurrence directly into the two ERI outputs so no
    // full-length EMA scratch series or second transformation pass is needed.
    if crate::math::leading_warmup(close) > 0 {
        bull[..p - 1].fill(f64::NAN);
        bear[..p - 1].fill(f64::NAN);
        let ema_values = ema(close, p)?;
        for i in p - 1..len {
            let average = ema_values[i];
            bull[i] = high[i] - average;
            bear[i] = low[i] - average;
        }
    } else {
        bull[..p - 1].fill(f64::NAN);
        bear[..p - 1].fill(f64::NAN);
        let mut seed_sum = 0.0;
        for (index, &value) in close[..p].iter().enumerate() {
            if !value.is_finite() {
                return Err(TaError::InvalidParameter {
                    name: "input".to_string(),
                    constraint: format!("non-finite value at index {index}"),
                });
            }
            seed_sum += value;
        }
        let k = crate::utils::smoothing_factor(p);
        let mut average = seed_sum / p as f64;
        bull[p - 1] = high[p - 1] - average;
        bear[p - 1] = low[p - 1] - average;
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if len >= 4_096
            && std::is_x86_feature_detected!("avx2")
            && std::is_x86_feature_detected!("fma")
        {
            if let Some(index) = unsafe {
                eri_steady_avx2_fma(
                    high,
                    low,
                    close,
                    &mut bull,
                    &mut bear,
                    p,
                    average,
                    k,
                    1.0 - k,
                )
            } {
                return Err(TaError::InvalidParameter {
                    name: "input".to_string(),
                    constraint: format!("non-finite value at index {index}"),
                });
            }
            return Ok(EriResult {
                bullpower: Array1::from_vec(bull),
                bearpower: Array1::from_vec(bear),
            });
        }
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("fma") {
            if let Some(index) = unsafe {
                eri_steady_fma(
                    high,
                    low,
                    close,
                    &mut bull,
                    &mut bear,
                    p,
                    average,
                    k,
                    1.0 - k,
                )
            } {
                return Err(TaError::InvalidParameter {
                    name: "input".to_string(),
                    constraint: format!("non-finite value at index {index}"),
                });
            }
            return Ok(EriResult {
                bullpower: Array1::from_vec(bull),
                bearpower: Array1::from_vec(bear),
            });
        }
        for i in p..len {
            if !close[i].is_finite() {
                return Err(TaError::InvalidParameter {
                    name: "input".to_string(),
                    constraint: format!("non-finite value at index {i}"),
                });
            }
            average = (close[i] - average) * k + average;
            bull[i] = high[i] - average;
            bear[i] = low[i] - average;
        }
    }
    Ok(EriResult {
        bullpower: Array1::from_vec(bull),
        bearpower: Array1::from_vec(bear),
    })
}

pub fn fosc(close: &[f64], p: usize) -> Result<Array1<f64>> {
    period("timeperiod", p, 2)?;
    validate_input(close.len(), p + 1)?;
    let mut out = crate::utils::uninit_output(close.len());
    out[..p].fill(f64::NAN);
    let sx = (p * (p - 1) / 2) as f64;
    let sx2 = (p * (p - 1) * (2 * p - 1) / 6) as f64;
    let div = sx * sx - p as f64 * sx2;
    let inv_div = 1.0 / div;
    let inv_period = 1.0 / p as f64;
    let mut sy = 0.0;
    let mut sxy = 0.0;
    let mut invalid_count = 0usize;
    for (j, &value) in close[..p].iter().enumerate() {
        sy += value;
        sxy += (p - 1 - j) as f64 * value;
        invalid_count += usize::from(!value.is_finite());
    }
    for i in p..close.len() {
        if invalid_count == 0 && (i - p) % 128 != 0 {
            // Sliding the window one row toward the present shifts each
            // retained value's regression weight up by one. Update both
            // moments in O(1) instead of rescanning `p` observations.
            let oldest = close[i - p - 1];
            let newest = close[i - 1];
            sxy += sy - p as f64 * oldest;
            sy += newest - oldest;
            invalid_count += usize::from(!newest.is_finite());
        } else {
            // Rebase periodically to bound accumulated floating-point drift.
            // Non-finite windows are evaluated in the original summation
            // order so their NaN/infinity behavior stays unchanged.
            let window = &close[i - p..i];
            sy = 0.0;
            sxy = 0.0;
            invalid_count = 0;
            for (j, &value) in window.iter().enumerate() {
                sy += value;
                sxy += (p - 1 - j) as f64 * value;
                invalid_count += usize::from(!value.is_finite());
            }
        }
        let m = (p as f64 * sxy - sx * sy) * inv_div;
        let b = (sy - m * sx) * inv_period;
        out[i] = if close[i] == 0.0 {
            0.0
        } else {
            100.0 * (close[i] - (m * p as f64 + b)) / close[i]
        };
    }
    Ok(Array1::from_vec(out))
}

pub fn fractal(high: &[f64], low: &[f64], left: usize, right: usize) -> Result<FractalResult> {
    let (swinghigh, swinglow) = fractal_impl::<f64>(high, low, left, right)?;
    Ok(FractalResult {
        swinghigh,
        swinglow,
    })
}

/// TA-Lib-compatible integer signal output without an intermediate f64 copy.
pub fn fractal_i32(
    high: &[f64],
    low: &[f64],
    left: usize,
    right: usize,
) -> Result<(Array1<i32>, Array1<i32>)> {
    fractal_impl::<i32>(high, low, left, right)
}

trait FractalValue: Copy {
    fn warmup() -> Self;
    fn signal(is_pivot: bool) -> Self;
}

impl FractalValue for f64 {
    #[inline]
    fn warmup() -> Self {
        f64::NAN
    }

    #[inline]
    fn signal(is_pivot: bool) -> Self {
        if is_pivot {
            100.0
        } else {
            0.0
        }
    }
}

impl FractalValue for i32 {
    #[inline]
    fn warmup() -> Self {
        0
    }

    #[inline]
    fn signal(is_pivot: bool) -> Self {
        if is_pivot {
            100
        } else {
            0
        }
    }
}

fn fractal_impl<T: FractalValue>(
    high: &[f64],
    low: &[f64],
    left: usize,
    right: usize,
) -> Result<(Array1<T>, Array1<T>)> {
    let len = same_len("high, low", &[high, low])?;
    period("leftbars", left, 1)?;
    period("rightbars", right, 1)?;
    let window = left
        .checked_add(right)
        .and_then(|value| value.checked_add(1))
        .ok_or(TaError::InvalidParameter {
            name: "leftbars, rightbars".to_string(),
            constraint: "combined window must fit in usize".to_string(),
        })?;
    validate_input(len, window)?;
    let start = window - 1;
    let mut sh = Vec::with_capacity(len);
    sh.resize(start, T::warmup());
    let mut sl = Vec::with_capacity(len);
    sl.resize(start, T::warmup());
    let sh_spare = sh.spare_capacity_mut();
    let sl_spare = sl.spare_capacity_mut();
    if left == 2 && right == 2 {
        for i in start..len {
            let pivot = i - 2;
            let highest = high[i - 4].max(high[i - 3]).max(high[i - 1]).max(high[i]);
            let lowest = low[i - 4].min(low[i - 3]).min(low[i - 1]).min(low[i]);
            sh_spare[i - start].write(T::signal(high[pivot] > highest));
            sl_spare[i - start].write(T::signal(low[pivot] < lowest));
        }
    } else if window <= 17 {
        // For compact neighborhoods, a direct pair of scans beats the four
        // monotonic queues' bookkeeping while still avoiding a pivot branch.
        for i in start..len {
            let pivot = i - right;
            let mut highest = f64::NEG_INFINITY;
            let mut lowest = f64::INFINITY;
            for j in i - left - right..pivot {
                highest = highest.max(high[j]);
                lowest = lowest.min(low[j]);
            }
            for j in pivot + 1..=i {
                highest = highest.max(high[j]);
                lowest = lowest.min(low[j]);
            }
            sh_spare[i - start].write(T::signal(high[pivot] > highest));
            sl_spare[i - start].write(T::signal(low[pivot] < lowest));
        }
    } else {
        let mut left_high = std::collections::VecDeque::with_capacity(left);
        let mut left_low = std::collections::VecDeque::with_capacity(left);
        let mut right_high = std::collections::VecDeque::with_capacity(right);
        let mut right_low = std::collections::VecDeque::with_capacity(right);
        for i in 0..len {
            fractal_push_extreme::<true>(&mut right_high, high, i);
            fractal_push_extreme::<false>(&mut right_low, low, i);
            let right_start = i.saturating_add(1).saturating_sub(right);
            fractal_expire_before(&mut right_high, right_start);
            fractal_expire_before(&mut right_low, right_start);

            if i > right {
                let pivot = i - right;
                fractal_push_extreme::<true>(&mut left_high, high, pivot - 1);
                fractal_push_extreme::<false>(&mut left_low, low, pivot - 1);
                let left_start = pivot.saturating_sub(left);
                fractal_expire_before(&mut left_high, left_start);
                fractal_expire_before(&mut left_low, left_start);
            }

            if i >= start {
                let pivot = i - right;
                let highest = fractal_extreme::<true>(&left_high, high)
                    .max(fractal_extreme::<true>(&right_high, high));
                let lowest = fractal_extreme::<false>(&left_low, low)
                    .min(fractal_extreme::<false>(&right_low, low));
                sh_spare[i - start].write(T::signal(high[pivot] > highest));
                sl_spare[i - start].write(T::signal(low[pivot] < lowest));
            }
        }
    }
    // The warm-up prefix and every calculated output slot are initialized.
    unsafe {
        sh.set_len(len);
        sl.set_len(len);
    }
    Ok((Array1::from_vec(sh), Array1::from_vec(sl)))
}

#[inline]
fn fractal_push_extreme<const WANT_MAX: bool>(
    deque: &mut std::collections::VecDeque<usize>,
    values: &[f64],
    index: usize,
) {
    let value = values[index];
    if value.is_nan() {
        return;
    }
    while let Some(&back) = deque.back() {
        let dominated = if WANT_MAX {
            values[back] <= value
        } else {
            values[back] >= value
        };
        if dominated {
            deque.pop_back();
        } else {
            break;
        }
    }
    deque.push_back(index);
}

#[inline]
fn fractal_expire_before(deque: &mut std::collections::VecDeque<usize>, start: usize) {
    while deque.front().is_some_and(|&index| index < start) {
        deque.pop_front();
    }
}

#[inline]
fn fractal_extreme<const WANT_MAX: bool>(
    deque: &std::collections::VecDeque<usize>,
    values: &[f64],
) -> f64 {
    match deque.front() {
        Some(&index) => values[index],
        None if WANT_MAX => f64::NEG_INFINITY,
        None => f64::INFINITY,
    }
}

pub fn kc(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    p: usize,
    atr_p: usize,
    dev: f64,
) -> Result<KcResult> {
    let len = same_len("high, low, close", &[high, low, close])?;
    period("timeperiod", p, 2)?;
    period("atrperiod", atr_p, 1)?;
    validate_input(len, p.max(atr_p) + 1)?;
    kc_finite_fused(high, low, close, p, atr_p, dev)
}

/// Compatibility calculation for inputs containing NaN or infinity. The
/// common finite path detects exceptional values as it reads the data and
/// falls back here, avoiding a separate full-input validation scan.
fn kc_nonfinite(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    p: usize,
    atr_p: usize,
    dev: f64,
) -> Result<KcResult> {
    let len = close.len();
    let tp: Vec<f64> = high
        .iter()
        .zip(low)
        .zip(close)
        .map(|((h, l), c)| (h + l + c) / 3.0)
        .collect();
    let middle = ema(&tp, p)?;
    let mut true_ranges = vec![f64::NAN; len];
    for i in 1..len {
        true_ranges[i] = (high[i] - low[i])
            .max((high[i] - close[i - 1]).abs())
            .max((low[i] - close[i - 1]).abs());
    }
    let mut av = vec![f64::NAN; len];
    let first = (p - 1).max(atr_p);
    let mut seed = 0.0;
    for i in first + 1 - atr_p..=first {
        seed += true_ranges[i];
    }
    let mut current = seed / atr_p as f64;
    av[first] = current;
    for i in first + 1..len {
        current += (true_ranges[i] - current) / atr_p as f64;
        av[i] = current;
    }
    let mut u = init_output(len);
    let mut l = init_output(len);
    for i in first..len {
        u[i] = middle[i] + dev * av[i];
        l[i] = middle[i] - dev * av[i];
    }
    let mut m = middle;
    for i in 0..first {
        m[i] = f64::NAN;
    }
    Ok(KcResult {
        upperband: u,
        middleband: m,
        lowerband: l,
    })
}

/// Fused finite-input Keltner calculation. The center EMA and ATR recurrence
/// are independent, so both can be updated in one pass without materializing
/// typical-price, true-range, EMA, and ATR scratch arrays.
fn kc_finite_fused(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    p: usize,
    atr_p: usize,
    dev: f64,
) -> Result<KcResult> {
    let len = close.len();
    let first = (p - 1).max(atr_p);
    let alpha = crate::utils::smoothing_factor(p);
    let inverse_atr_period = 1.0 / atr_p as f64;
    let mut middle = crate::utils::uninit_output(len);
    let mut upper = crate::utils::uninit_output(len);
    let mut lower = crate::utils::uninit_output(len);
    middle[..first].fill(f64::NAN);
    upper[..first].fill(f64::NAN);
    lower[..first].fill(f64::NAN);

    let seed_start = first + 1 - atr_p;
    let mut ema_sum = 0.0;
    for i in 0..p {
        let (h, l, c) = (high[i], low[i], close[i]);
        if !h.is_finite() || !l.is_finite() || !c.is_finite() {
            return kc_nonfinite(high, low, close, p, atr_p, dev);
        }
        ema_sum += (h + l + c) / 3.0;
    }
    let mut ema = ema_sum / p as f64;
    for i in p..=first {
        let (h, l, c) = (high[i], low[i], close[i]);
        if !h.is_finite() || !l.is_finite() || !c.is_finite() {
            return kc_nonfinite(high, low, close, p, atr_p, dev);
        }
        let typical = (h + l + c) / 3.0;
        ema = (typical - ema).mul_add(alpha, ema);
    }

    let mut atr = 0.0;
    for i in seed_start..=first {
        let (h, l, c, previous_close) = (high[i], low[i], close[i], close[i - 1]);
        if !h.is_finite() || !l.is_finite() || !c.is_finite() || !previous_close.is_finite() {
            return kc_nonfinite(high, low, close, p, atr_p, dev);
        }
        atr += (h - l)
            .max((h - previous_close).abs())
            .max((l - previous_close).abs());
    }
    atr /= atr_p as f64;
    middle[first] = ema;
    upper[first] = ema + dev * atr;
    lower[first] = ema - dev * atr;

    for i in first + 1..len {
        let (h, l, c, previous_close) = (high[i], low[i], close[i], close[i - 1]);
        if !h.is_finite() || !l.is_finite() || !c.is_finite() || !previous_close.is_finite() {
            return kc_nonfinite(high, low, close, p, atr_p, dev);
        }
        let typical = (h + l + c) / 3.0;
        ema = (typical - ema).mul_add(alpha, ema);
        let true_range = (h - l)
            .max((h - previous_close).abs())
            .max((l - previous_close).abs());
        atr += (true_range - atr) * inverse_atr_period;
        middle[i] = ema;
        upper[i] = ema + dev * atr;
        lower[i] = ema - dev * atr;
    }
    Ok(KcResult {
        upperband: Array1::from_vec(upper),
        middleband: Array1::from_vec(middle),
        lowerband: Array1::from_vec(lower),
    })
}

pub fn kdj(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    fast: usize,
    slow: usize,
    _slow_type: usize,
    signal: usize,
    _signal_type: usize,
) -> Result<KdjResult> {
    let len = same_len("high, low, close", &[high, low, close])?;
    period("fastk_period", fast, 1)?;
    period("slowk_period", slow, 1)?;
    period("slowd_period", signal, 1)?;
    validate_input(len, fast + slow + signal - 2)?;

    // Keep the established missing/infinite-value path: its batch RMA behavior
    // is the compatibility reference for partially missing series.
    if high
        .iter()
        .chain(low)
        .chain(close)
        .any(|value| !value.is_finite())
    {
        let (hi, lo) = rolling_minmax(high, low, fast);
        let mut raw = vec![f64::NAN; len];
        for i in fast - 1..len {
            let den = hi[i] - lo[i];
            raw[i] = if den == 0.0 {
                0.0
            } else {
                (close[i] - lo[i]) / den * 100.0
            };
        }
        let rawv = raw[fast - 1..].to_vec();
        let kv = rma_profile(&rawv, slow)?.to_vec();
        let dv = rma_profile(&kv[slow - 1..], signal)?;
        let base = fast - 1 + slow - 1;
        let valid_start = base + signal - 1;
        let mut k = Array1::from(crate::utils::uninit_output(len));
        let mut d = Array1::from(crate::utils::uninit_output(len));
        let mut j = Array1::from(crate::utils::uninit_output(len));
        k.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
        d.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
        j.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
        for i in signal - 1..dv.len() {
            let idx = base + i;
            if idx < len {
                d[idx] = dv[i];
                k[idx] = kv[idx - (fast - 1)];
                j[idx] = 3.0 * k[idx] - 2.0 * d[idx];
            }
        }
        return Ok(KdjResult { k, d, j });
    }

    let valid_start = fast + slow + signal - 3;
    let mut k = Array1::from(crate::utils::uninit_output(len));
    let mut d = Array1::from(crate::utils::uninit_output(len));
    let mut j = Array1::from(crate::utils::uninit_output(len));
    k.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
    d.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
    j.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);

    // The original batch composition materialized two extrema arrays, raw K,
    // the first RMA result, and a second copy of that result before applying
    // the signal RMA. The recurrence only needs the current raw value, current
    // K, and the two seed accumulators, so consume extrema as they are visited
    // and write the three public outputs once D has warmed up.
    let inverse_slow = 1.0 / slow as f64;
    let inverse_signal = 1.0 / signal as f64;
    let mut raw_count = 0usize;
    let mut raw_seed = 0.0;
    let mut k_value = f64::NAN;
    let mut k_valid = false;
    let mut k_count = 0usize;
    let mut d_seed = 0.0;
    let mut d_value = f64::NAN;
    let mut d_valid = false;

    // The common finite-input path gets dedicated monotonic rings. The shared
    // extrema visitor also handles NaNs and independently warmed high/low
    // series; those checks and VecDeque bookkeeping are unnecessary here after
    // the finite-input guard above.
    let cap = fast + 1;
    let mut max_queue = vec![0usize; cap];
    let mut min_queue = vec![0usize; cap];
    let (mut max_head, mut max_len) = (0usize, 0usize);
    let (mut min_head, mut min_len) = (0usize, 0usize);
    for i in 0..len {
        let hi = unsafe { *high.get_unchecked(i) };
        while max_len > 0 {
            let slot = talib_ring_back(max_head, max_len, cap);
            let back_idx = unsafe { *max_queue.get_unchecked(slot) };
            if unsafe { *high.get_unchecked(back_idx) } <= hi {
                max_len -= 1;
            } else {
                break;
            }
        }
        let slot = talib_ring_tail(max_head, max_len, cap);
        unsafe {
            *max_queue.get_unchecked_mut(slot) = i;
        }
        max_len += 1;
        if unsafe { *max_queue.get_unchecked(max_head) } + fast <= i {
            max_head = talib_ring_inc(max_head, cap);
            max_len -= 1;
        }

        let lo = unsafe { *low.get_unchecked(i) };
        while min_len > 0 {
            let slot = talib_ring_back(min_head, min_len, cap);
            let back_idx = unsafe { *min_queue.get_unchecked(slot) };
            if unsafe { *low.get_unchecked(back_idx) } >= lo {
                min_len -= 1;
            } else {
                break;
            }
        }
        let slot = talib_ring_tail(min_head, min_len, cap);
        unsafe {
            *min_queue.get_unchecked_mut(slot) = i;
        }
        min_len += 1;
        if unsafe { *min_queue.get_unchecked(min_head) } + fast <= i {
            min_head = talib_ring_inc(min_head, cap);
            min_len -= 1;
        }

        if i < fast - 1 {
            continue;
        }
        let highest = unsafe { *high.get_unchecked(*max_queue.get_unchecked(max_head)) };
        let lowest = unsafe { *low.get_unchecked(*min_queue.get_unchecked(min_head)) };
        let den = highest - lowest;
        let raw = if den == 0.0 {
            0.0
        } else {
            (unsafe { *close.get_unchecked(i) } - lowest) / den * 100.0
        };

        if !k_valid {
            raw_seed += raw;
            raw_count += 1;
            if raw_count == slow {
                k_value = raw_seed / slow as f64;
                k_valid = true;
            }
        } else {
            k_value += (raw - k_value) * inverse_slow;
        }

        if !k_valid {
            continue;
        }

        if !d_valid {
            d_seed += k_value;
            k_count += 1;
            if k_count == signal {
                d_value = d_seed / signal as f64;
                d_valid = true;
            }
        } else {
            d_value += (k_value - d_value) * inverse_signal;
        }

        if d_valid {
            d[i] = d_value;
            k[i] = k_value;
            j[i] = 3.0 * k_value - 2.0 * d_value;
        }
    }
    Ok(KdjResult { k, d, j })
}

#[inline(always)]
fn talib_ring_inc(pos: usize, cap: usize) -> usize {
    if pos + 1 == cap {
        0
    } else {
        pos + 1
    }
}

#[inline(always)]
fn talib_ring_back(head: usize, len: usize, cap: usize) -> usize {
    let index = head + len - 1;
    if index >= cap {
        index - cap
    } else {
        index
    }
}

#[inline(always)]
fn talib_ring_tail(head: usize, len: usize, cap: usize) -> usize {
    let index = head + len;
    if index >= cap {
        index - cap
    } else {
        index
    }
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn marketfi_avx2_into(
    high: &[f64],
    low: &[f64],
    volume: &[f64],
    output: &mut [f64],
) -> usize {
    use core::arch::x86_64::*;

    let len = high
        .len()
        .min(low.len())
        .min(volume.len())
        .min(output.len());
    let chunks = len / 4;
    let zero = _mm256_setzero_pd();
    let one = _mm256_set1_pd(1.0);
    for chunk in 0..chunks {
        let index = chunk * 4;
        // SAFETY: the caller checks AVX2 support; every vector load/store is
        // within the validated equal-length slices and the caller's output.
        unsafe {
            let h = _mm256_loadu_pd(high.as_ptr().add(index));
            let l = _mm256_loadu_pd(low.as_ptr().add(index));
            let v = _mm256_loadu_pd(volume.as_ptr().add(index));
            let is_zero = _mm256_cmp_pd(v, zero, _CMP_EQ_OQ);
            let values = if _mm256_movemask_pd(is_zero) == 0 {
                _mm256_div_pd(_mm256_sub_pd(h, l), v)
            } else {
                let safe_volume = _mm256_blendv_pd(v, one, is_zero);
                let ratio = _mm256_div_pd(_mm256_sub_pd(h, l), safe_volume);
                _mm256_blendv_pd(ratio, zero, is_zero)
            };
            _mm256_storeu_pd(output.as_mut_ptr().add(index), values);
        }
    }
    chunks * 4
}

pub fn marketfi(high: &[f64], low: &[f64], volume: &[f64]) -> Result<Array1<f64>> {
    let len = same_len("high, low, volume", &[high, low, volume])?;
    validate_input(len, 1)?;
    let mut out = crate::utils::uninit_output(len);

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    let mut start = 0usize;
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    let start = 0usize;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        start = unsafe { marketfi_avx2_into(high, low, volume, &mut out) };
    }

    for i in start..len {
        out[i] = if volume[i] == 0.0 {
            0.0
        } else {
            (high[i] - low[i]) / volume[i]
        };
    }
    Ok(Array1::from_vec(out))
}

pub fn massi(high: &[f64], low: &[f64], fast: usize, slow: usize) -> Result<Array1<f64>> {
    let len = same_len("high, low", &[high, low])?;
    period("fastperiod", fast, 1)?;
    period("slowperiod", slow, 1)?;
    let lookback_ema2 = (fast - 1) * 2;
    let lookback_total = lookback_ema2 + slow - 1;
    validate_input(len, lookback_total + 1)?;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if len - lookback_total >= 256 && std::is_x86_feature_detected!("fma") {
        // SAFETY: runtime detection establishes FMA support. The helper keeps
        // the same seed, error checks, warm-up, and ring-buffer order.
        return unsafe { massi_fma(high, low, fast, slow, len, lookback_total) };
    }
    massi_compute::<false>(high, low, fast, slow, len, lookback_total)
}

#[inline(always)]
fn massi_ema_update<const USE_FMA: bool>(value: f64, previous: f64, alpha: f64) -> f64 {
    if USE_FMA {
        (value - previous).mul_add(alpha, previous)
    } else {
        ((value - previous) * alpha) + previous
    }
}

#[inline(always)]
fn massi_compute<const USE_FMA: bool>(
    high: &[f64],
    low: &[f64],
    fast: usize,
    slow: usize,
    len: usize,
    lookback_total: usize,
) -> Result<Array1<f64>> {
    let lookback_ema = fast - 1;
    let lookback_ema2 = lookback_ema * 2;
    let mut out = crate::utils::uninit_output(len);
    out[..lookback_total].fill(f64::NAN);
    let mut ratio_ring = vec![0.0; slow];
    let mut ring_index = 0usize;
    let mut rolling_total = 0.0;
    let mut ema1 = 0.0;
    let mut ema2 = 0.0;
    let mut sum1 = 0.0;
    let mut sum2 = 0.0;
    let k = 2.0 / (fast as f64 + 1.0);

    // Keep the short initialization phase separate from the steady-state
    // recurrence. Once the first complete output window is reached, all EMA
    // seeds and ring-buffer state are established, so the hot loop does not
    // need to retest the warm-up boundaries on every row.
    for today in 0..lookback_total {
        let range = high[today] - low[today];
        if !range.is_finite() {
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {today}"),
            });
        }

        if today < fast {
            sum1 += range;
            if today == fast - 1 {
                ema1 = sum1 / fast as f64;
            }
        } else {
            ema1 = massi_ema_update::<USE_FMA>(range, ema1, k);
        }

        if today >= lookback_ema {
            let second_index = today - lookback_ema;
            if !ema1.is_finite() {
                return Err(TaError::InvalidParameter {
                    name: "input".to_string(),
                    constraint: format!("non-finite value at index {second_index}"),
                });
            }
            if second_index < fast {
                sum2 += ema1;
                if second_index == fast - 1 {
                    ema2 = sum2 / fast as f64;
                }
            } else {
                ema2 = massi_ema_update::<USE_FMA>(ema1, ema2, k);
            }
        }

        if today >= lookback_ema2 {
            let ratio = if ema2 == 0.0 { 1.0 } else { ema1 / ema2 };
            rolling_total += ratio;
            ratio_ring[ring_index] = ratio;
            ring_index += 1;
            if ring_index == slow {
                ring_index = 0;
            }

            if today >= lookback_total {
                out[today] = rolling_total;
                // Match TA-Lib's TA_SUM order: add the new ratio, publish the
                // total, then remove the oldest entry from the next window.
                rolling_total -= ratio_ring[ring_index];
            }
        }
    }

    for today in lookback_total..len {
        let range = high[today] - low[today];
        if !range.is_finite() {
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {today}"),
            });
        }

        ema1 = massi_ema_update::<USE_FMA>(range, ema1, k);
        let second_index = today - lookback_ema;
        if !ema1.is_finite() {
            return Err(TaError::InvalidParameter {
                name: "input".to_string(),
                constraint: format!("non-finite value at index {second_index}"),
            });
        }
        ema2 = massi_ema_update::<USE_FMA>(ema1, ema2, k);

        let ratio = if ema2 == 0.0 { 1.0 } else { ema1 / ema2 };
        rolling_total += ratio;
        ratio_ring[ring_index] = ratio;
        ring_index += 1;
        if ring_index == slow {
            ring_index = 0;
        }
        out[today] = rolling_total;
        // Match TA-Lib's TA_SUM order: publish the current full window, then
        // evict its oldest element for the next output.
        rolling_total -= ratio_ring[ring_index];
    }
    Ok(Array1::from_vec(out))
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn massi_fma(
    high: &[f64],
    low: &[f64],
    fast: usize,
    slow: usize,
    len: usize,
    lookback_total: usize,
) -> Result<Array1<f64>> {
    massi_compute::<true>(high, low, fast, slow, len, lookback_total)
}

pub fn percentile(input: &[f64], p: usize, pct: f64) -> Result<Array1<f64>> {
    period("timeperiod", p, 2)?;
    validate_param("percentile", "between 0 and 100", || {
        (0.0..=100.0).contains(&pct)
    })?;
    validate_input(input.len(), p)?;
    let mut out = crate::utils::uninit_output(input.len());
    out[..p - 1].fill(f64::NAN);
    let rank = ((pct * p as f64 / 100.0).ceil() as usize).clamp(1, p);
    if input.iter().all(|value| value.is_finite()) {
        let mut ordered = input[..p].to_vec();
        ordered.sort_by(|a, b| a.partial_cmp(b).expect("finite values are comparable"));
        let mut ring = input[..p].to_vec();
        let mut ring_index = 0;
        for i in p - 1..input.len() {
            out[i] = ordered[rank - 1];
            let next_index = i + 1;
            if next_index < input.len() {
                let leaving = ring[ring_index];
                // Equal values stay in arrival order, matching the reference
                // rolling window even for signed zero.
                let mut leaving_lo = 0;
                let mut leaving_hi = p;
                while leaving_lo < leaving_hi {
                    let mid = leaving_lo + (leaving_hi - leaving_lo) / 2;
                    if ordered[mid] < leaving {
                        leaving_lo = mid + 1;
                    } else {
                        leaving_hi = mid;
                    }
                }
                let leaving_index = leaving_lo;
                let entering = input[next_index];
                // Locate the stable insertion point with the old value omitted,
                // then perform just one contiguous shift for this update.
                let mut lo = 0;
                let mut hi = p - 1;
                while lo < hi {
                    let mid = lo + (hi - lo) / 2;
                    let ordered_index = if mid >= leaving_index { mid + 1 } else { mid };
                    if ordered[ordered_index] <= entering {
                        lo = mid + 1;
                    } else {
                        hi = mid;
                    }
                }
                let insertion_index = lo;
                if insertion_index < leaving_index {
                    ordered.copy_within(insertion_index..leaving_index, insertion_index + 1);
                    ordered[insertion_index] = entering;
                } else if insertion_index > leaving_index {
                    ordered.copy_within(leaving_index + 1..=insertion_index, leaving_index);
                    ordered[insertion_index] = entering;
                } else {
                    ordered[leaving_index] = entering;
                }
                ring[ring_index] = entering;
                ring_index += 1;
                if ring_index == p {
                    ring_index = 0;
                }
            }
        }
    } else {
        // Preserve deterministic handling of NaN and infinities. Market-data
        // finite inputs use the rolling fast path above.
        for i in p - 1..input.len() {
            let mut window = input[i + 1 - p..=i].to_vec();
            window.sort_by(f64::total_cmp);
            out[i] = window[rank - 1];
        }
    }
    Ok(Array1::from_vec(out))
}

pub fn pvo(volume: &[f64], fast: usize, slow: usize, _ma_type: usize) -> Result<Array1<f64>> {
    period("fastperiod", fast, 1)?;
    period("slowperiod", slow, 1)?;
    validate_input(volume.len(), fast.max(slow))?;
    let f = ema(volume, fast)?;
    let s = ema(volume, slow)?;
    let mut out = init_output(volume.len());
    for i in slow.max(fast) - 1..volume.len() {
        out[i] = if s[i] == 0.0 {
            0.0
        } else {
            (f[i] - s[i]) / s[i] * 100.0
        };
    }
    Ok(out)
}

pub fn qstick(open: &[f64], close: &[f64], p: usize) -> Result<Array1<f64>> {
    let len = same_len("open, close", &[open, close])?;
    period("timeperiod", p, 1)?;
    validate_input(len, p)?;

    if let Some(output) = qstick_finite_fused(open, close, p) {
        return Ok(output);
    }

    let x: Vec<f64> = close.iter().zip(open).map(|(c, o)| c - o).collect();
    sma(&x, p)
}

fn qstick_finite_fused(open: &[f64], close: &[f64], period: usize) -> Option<Array1<f64>> {
    let len = open.len();
    let mut output = crate::utils::uninit_output(len);
    output[..period - 1].fill(f64::NAN);
    let inv_period = 1.0 / period as f64;

    let mut sum = 0.0;
    for index in 0..period {
        let body = close[index] - open[index];
        if !body.is_finite() {
            return None;
        }
        sum += body;
    }
    if !sum.is_finite() {
        return None;
    }
    output[period - 1] = sum * inv_period;

    for index in period..len {
        let entering = close[index] - open[index];
        let leaving = close[index - period] - open[index - period];
        // Every outgoing body passed this check when it entered the sum or
        // during the initial seed. Only new bodies need checking on this step.
        if !entering.is_finite() {
            return None;
        }
        sum += entering - leaving;
        if !sum.is_finite() {
            return None;
        }
        output[index] = sum * inv_period;
    }
    Some(Array1::from_vec(output))
}

#[cfg(test)]
mod qstick_fused_tests {
    use super::*;

    #[test]
    fn qstick_fused_matches_materialized_sma() {
        let open = (0..2048)
            .map(|index| 100.0 + (index as f64 * 0.017).sin() * 3.0)
            .collect::<Vec<_>>();
        let close = (0..2048)
            .map(|index| 100.0 + (index as f64 * 0.021).cos() * 2.0)
            .collect::<Vec<_>>();
        let bodies = close
            .iter()
            .zip(&open)
            .map(|(close, open)| close - open)
            .collect::<Vec<_>>();
        for period in [1, 2, 3, 10, 17, 64, 252] {
            let actual = qstick(&open, &close, period).unwrap();
            let expected = crate::math::moving_avg::sma(&bodies, period).unwrap();
            for (index, (actual, expected)) in actual.iter().zip(expected.iter()).enumerate() {
                if expected.is_nan() {
                    assert!(actual.is_nan(), "period={period}, index={index}");
                } else {
                    assert!(
                        (actual - expected).abs() <= 1e-12,
                        "period={period}, index={index}, actual={actual}, expected={expected}"
                    );
                }
            }
        }
    }

    #[test]
    fn qstick_non_finite_falls_back_to_existing_contract() {
        let open = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut close = [1.5, 2.5, 3.5, 4.5, 5.5, 6.5];
        close[3] = f64::NAN;
        assert!(qstick(&open, &close, 2).is_err());
    }
}

pub fn rvi_profile(input: &[f64], p: usize, std_p: usize) -> Result<Array1<f64>> {
    period("timeperiod", p, 1)?;
    period("stddevperiod", std_p, 2)?;
    let required = p.checked_add(std_p - 1).ok_or(TaError::InvalidParameter {
        name: "periods".to_string(),
        constraint: "combined lookback must fit in usize".to_string(),
    })?;
    validate_input(input.len(), required)?;

    let len = input.len();
    if p == 14 && std_p == 10 && len >= 1_000_000 {
        return rvi_profile_finite::<14, 10>(input, p, std_p);
    }
    if len >= 4_096 {
        return rvi_profile_finite::<0, 0>(input, p, std_p);
    }
    let base = std_p - 1;
    let first_output = base + p - 1;
    let mut out = Vec::with_capacity(len);
    out.resize(first_output, f64::NAN);
    let out_spare = out.spare_capacity_mut();
    let mut shift = input[0];
    let mut period_total = 0.0;
    let mut square_total = 0.0;
    for &value in &input[..base] {
        if !value.is_finite() {
            return rvi_profile_reference(input, p, std_p);
        }
        let centered = value - shift;
        period_total += centered;
        square_total += centered * centered;
    }
    let mut trailing = 0;
    let mut peak_square_total = square_total;
    let mut bars_since_reseed = std_p.saturating_mul(32);
    let mut up_total = 0.0;
    let mut down_total = 0.0;
    let mut today = base;

    for _ in 0..p {
        let Some(sigma) = rvi_next_sigma(
            input,
            today,
            std_p,
            &mut shift,
            &mut period_total,
            &mut square_total,
            &mut trailing,
            &mut peak_square_total,
            &mut bars_since_reseed,
        ) else {
            return rvi_profile_reference(input, p, std_p);
        };
        let delta = input[today] - input[today - 1];
        if delta > 0.0 {
            up_total += sigma;
        } else if delta < 0.0 {
            down_total += sigma;
        }
        today += 1;
    }

    let mut up_rma = up_total / p as f64;
    let mut down_rma = down_total / p as f64;
    let denominator = up_rma + down_rma;
    out_spare[0].write(if denominator == 0.0 {
        50.0
    } else {
        100.0 * (up_rma / denominator)
    });

    let beta = (p - 1) as f64 / p as f64;
    let alpha = 1.0 - beta;
    for i in first_output + 1..len {
        let Some(sigma) = rvi_next_sigma(
            input,
            today,
            std_p,
            &mut shift,
            &mut period_total,
            &mut square_total,
            &mut trailing,
            &mut peak_square_total,
            &mut bars_since_reseed,
        ) else {
            return rvi_profile_reference(input, p, std_p);
        };
        let delta = input[today] - input[today - 1];
        if delta > 0.0 {
            up_rma = alpha * sigma + beta * up_rma;
            down_rma *= beta;
        } else if delta < 0.0 {
            up_rma *= beta;
            down_rma = alpha * sigma + beta * down_rma;
        } else {
            up_rma *= beta;
            down_rma *= beta;
        }
        let denominator = up_rma + down_rma;
        out_spare[i - first_output].write(if denominator == 0.0 {
            50.0
        } else {
            100.0 * (up_rma / denominator)
        });
        today += 1;
    }

    // Warm-up and every post-lookback result have been initialized.
    unsafe { out.set_len(len) };
    Ok(Array1::from_vec(out))
}

fn rvi_profile_finite<const P: usize, const STD_P: usize>(
    input: &[f64],
    runtime_p: usize,
    runtime_std_p: usize,
) -> Result<Array1<f64>> {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("fma") {
        // SAFETY: runtime detection confirms FMA support. The specialized
        // kernel preserves the same fallback behavior for non-finite input.
        return unsafe { rvi_profile_finite_fma::<P, STD_P>(input, runtime_p, runtime_std_p) };
    }
    rvi_profile_finite_inner::<P, STD_P, false>(input, runtime_p, runtime_std_p)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn rvi_profile_finite_fma<const P: usize, const STD_P: usize>(
    input: &[f64],
    runtime_p: usize,
    runtime_std_p: usize,
) -> Result<Array1<f64>> {
    rvi_profile_finite_inner::<P, STD_P, true>(input, runtime_p, runtime_std_p)
}

#[inline(always)]
fn rvi_ema_update<const USE_FMA: bool>(sigma: f64, previous: f64, alpha: f64, beta: f64) -> f64 {
    if USE_FMA {
        alpha.mul_add(sigma, beta * previous)
    } else {
        alpha * sigma + beta * previous
    }
}

#[inline(always)]
fn rvi_profile_finite_inner<const P: usize, const STD_P: usize, const USE_FMA: bool>(
    input: &[f64],
    runtime_p: usize,
    runtime_std_p: usize,
) -> Result<Array1<f64>> {
    let p = if P == 0 { runtime_p } else { P };
    let std_p = if STD_P == 0 { runtime_std_p } else { STD_P };
    let len = input.len();
    let base = std_p - 1;
    let first_output = base + p - 1;
    let mut out = Vec::with_capacity(len);
    out.resize(first_output, f64::NAN);
    let out_spare = out.spare_capacity_mut();
    let mut shift = input[0];
    let mut period_total = 0.0;
    let mut square_total = 0.0;
    for &value in &input[..base] {
        if !value.is_finite() {
            return rvi_profile_reference(input, p, std_p);
        }
        let centered = value - shift;
        period_total += centered;
        square_total += centered * centered;
    }
    let mut trailing = 0;
    let mut peak_square_total = square_total;
    let mut bars_since_reseed = std_p.saturating_mul(32);
    let mut up_total = 0.0;
    let mut down_total = 0.0;
    let mut today = base;

    for _ in 0..p {
        let Some(sigma) = rvi_next_sigma_finite(
            input,
            today,
            std_p,
            &mut shift,
            &mut period_total,
            &mut square_total,
            &mut trailing,
            &mut peak_square_total,
            &mut bars_since_reseed,
        ) else {
            return rvi_profile_reference(input, p, std_p);
        };
        let delta = input[today] - input[today - 1];
        if delta > 0.0 {
            up_total += sigma;
        } else if delta < 0.0 {
            down_total += sigma;
        }
        today += 1;
    }

    let mut up_rma = up_total / p as f64;
    let mut down_rma = down_total / p as f64;
    let denominator = up_rma + down_rma;
    out_spare[0].write(if denominator == 0.0 {
        50.0
    } else {
        100.0 * (up_rma / denominator)
    });

    let beta = (p - 1) as f64 / p as f64;
    let alpha = 1.0 - beta;
    for i in first_output + 1..len {
        let Some(sigma) = rvi_next_sigma_finite(
            input,
            today,
            std_p,
            &mut shift,
            &mut period_total,
            &mut square_total,
            &mut trailing,
            &mut peak_square_total,
            &mut bars_since_reseed,
        ) else {
            return rvi_profile_reference(input, p, std_p);
        };
        let delta = input[today] - input[today - 1];
        if delta > 0.0 {
            up_rma = rvi_ema_update::<USE_FMA>(sigma, up_rma, alpha, beta);
            down_rma *= beta;
        } else if delta < 0.0 {
            up_rma *= beta;
            down_rma = rvi_ema_update::<USE_FMA>(sigma, down_rma, alpha, beta);
        } else {
            up_rma *= beta;
            down_rma *= beta;
        }
        let denominator = up_rma + down_rma;
        out_spare[i - first_output].write(if denominator == 0.0 {
            50.0
        } else {
            100.0 * (up_rma / denominator)
        });
        today += 1;
    }

    // Warm-up and every post-lookback result have been initialized.
    unsafe { out.set_len(len) };
    Ok(Array1::from_vec(out))
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn rvi_next_sigma(
    input: &[f64],
    today: usize,
    period: usize,
    shift: &mut f64,
    period_total: &mut f64,
    square_total: &mut f64,
    trailing: &mut usize,
    peak_square_total: &mut f64,
    bars_since_reseed: &mut usize,
) -> Option<f64> {
    let current = *input.get(today)?;
    if !current.is_finite() {
        return None;
    }
    let centered = current - *shift;
    *period_total += centered;
    *square_total += centered * centered;
    *peak_square_total = (*peak_square_total).max(*square_total);

    let inverse_period = 1.0 / period as f64;
    let mean = *period_total * inverse_period;
    let mut variance = *square_total * inverse_period - mean * mean;
    let outgoing = *input.get(*trailing)? - *shift;
    *period_total -= outgoing;
    *square_total -= outgoing * outgoing;
    *trailing += 1;

    *bars_since_reseed = bars_since_reseed.saturating_sub(1);
    if variance < 1e-6 * (*peak_square_total * inverse_period) || *bars_since_reseed == 0 {
        *bars_since_reseed = period.saturating_mul(32);
        let window_start = today + 1 - period;
        let window = input.get(window_start..=today)?;
        let mut window_sum = 0.0;
        for &value in window {
            if !value.is_finite() {
                return None;
            }
            window_sum += value;
        }
        *shift = window_sum * inverse_period;
        *period_total = 0.0;
        *square_total = 0.0;
        for &value in window {
            let centered = value - *shift;
            *period_total += centered;
            *square_total += centered * centered;
        }
        let mean = *period_total * inverse_period;
        variance = *square_total * inverse_period - mean * mean;
        if variance < 1e-6 * (*square_total * inverse_period) {
            *shift = current;
            *period_total = 0.0;
            *square_total = 0.0;
            for &value in window {
                let centered = value - *shift;
                *period_total += centered;
                *square_total += centered * centered;
            }
            let mean = *period_total * inverse_period;
            variance = *square_total * inverse_period - mean * mean;
        }
        *peak_square_total = *square_total;
        if variance < 1e-12 * (*square_total * inverse_period) {
            variance = 0.0;
        }
        let outgoing = input[window_start] - *shift;
        *period_total -= outgoing;
        *square_total -= outgoing * outgoing;
        *trailing = window_start + 1;
    }

    if !variance.is_finite() || !period_total.is_finite() || !square_total.is_finite() {
        return None;
    }
    Some(variance.sqrt())
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn rvi_next_sigma_finite(
    input: &[f64],
    today: usize,
    period: usize,
    shift: &mut f64,
    period_total: &mut f64,
    square_total: &mut f64,
    trailing: &mut usize,
    peak_square_total: &mut f64,
    bars_since_reseed: &mut usize,
) -> Option<f64> {
    // Each current value is checked before it joins the rolling window. Period
    // and output-length validation guarantee that these indices remain in bounds.
    // SAFETY: each `today` is within the validated input range, and `trailing`
    // starts at zero then advances with the same recurrence as `today`.
    let current = unsafe { *input.get_unchecked(today) };
    if !current.is_finite() {
        return None;
    }
    let centered = current - *shift;
    *period_total += centered;
    *square_total += centered * centered;
    *peak_square_total = (*peak_square_total).max(*square_total);

    let inverse_period = 1.0 / period as f64;
    let mean = *period_total * inverse_period;
    let mut variance = *square_total * inverse_period - mean * mean;
    // SAFETY: on each iteration the outgoing index trails `today` by at most
    // one validated period and is reset to `window_start + 1` after reseeding.
    let outgoing = unsafe { *input.get_unchecked(*trailing) } - *shift;
    *period_total -= outgoing;
    *square_total -= outgoing * outgoing;
    *trailing += 1;

    *bars_since_reseed = bars_since_reseed.saturating_sub(1);
    if variance < 1e-6 * (*peak_square_total * inverse_period) || *bars_since_reseed == 0 {
        *bars_since_reseed = period.saturating_mul(32);
        let window_start = today + 1 - period;
        let window = input.get(window_start..=today)?;
        let mut window_sum = 0.0;
        for &value in window {
            window_sum += value;
        }
        *shift = window_sum * inverse_period;
        *period_total = 0.0;
        *square_total = 0.0;
        for &value in window {
            let centered = value - *shift;
            *period_total += centered;
            *square_total += centered * centered;
        }
        let mean = *period_total * inverse_period;
        variance = *square_total * inverse_period - mean * mean;
        if variance < 1e-6 * (*square_total * inverse_period) {
            *shift = current;
            *period_total = 0.0;
            *square_total = 0.0;
            for &value in window {
                let centered = value - *shift;
                *period_total += centered;
                *square_total += centered * centered;
            }
            let mean = *period_total * inverse_period;
            variance = *square_total * inverse_period - mean * mean;
        }
        *peak_square_total = *square_total;
        if variance < 1e-12 * (*square_total * inverse_period) {
            variance = 0.0;
        }
        let outgoing = window[0] - *shift;
        *period_total -= outgoing;
        *square_total -= outgoing * outgoing;
        *trailing = window_start + 1;
    }

    if !variance.is_finite() || !period_total.is_finite() || !square_total.is_finite() {
        return None;
    }
    Some(variance.sqrt())
}

fn rvi_profile_reference(input: &[f64], p: usize, std_p: usize) -> Result<Array1<f64>> {
    let len = input.len();
    let mut sigma = vec![f64::NAN; len];
    for i in std_p - 1..len {
        let window = &input[i + 1 - std_p..=i];
        let mean = window.iter().sum::<f64>() / std_p as f64;
        sigma[i] =
            (window.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / std_p as f64).sqrt();
    }
    let mut up = vec![0.0; len];
    let mut down = vec![0.0; len];
    for i in 1..len {
        if input[i] > input[i - 1] {
            up[i] = sigma[i];
        } else if input[i] < input[i - 1] {
            down[i] = sigma[i];
        }
    }
    let up_rma = rma_profile(&up[std_p - 1..], p)?;
    let down_rma = rma_profile(&down[std_p - 1..], p)?;
    let mut output = init_output(len);
    let base = std_p - 1;
    for i in 0..up_rma.len() {
        let index = base + i;
        if index < len {
            let denominator = up_rma[i] + down_rma[i];
            output[index] = if denominator == 0.0 {
                0.0
            } else {
                100.0 * up_rma[i] / denominator
            };
        }
    }
    Ok(output)
}

pub fn rvol(volume: &[f64], p: usize) -> Result<Array1<f64>> {
    period("timeperiod", p, 1)?;
    validate_input(volume.len(), p + 1)?;

    let len = volume.len();
    let mut out = Vec::with_capacity(len);
    out.resize(p, f64::NAN);
    let out_spare = out.spare_capacity_mut();
    let mut sum = volume[..p].iter().sum::<f64>();
    if !sum.is_finite() {
        return rvol_reference(volume, p);
    }
    let period_scale = p as f64;
    for i in p..len {
        let value = if sum == 0.0 {
            0.0
        } else if sum.abs() < f64::MIN_POSITIVE * period_scale {
            // Preserve the division-underflow behavior of volume / (sum / p)
            // for subnormal window totals.
            let average = sum / period_scale;
            if average == 0.0 {
                0.0
            } else {
                volume[i] / average
            }
        } else {
            let scaled_volume = volume[i] * period_scale;
            if volume[i].is_finite() && !scaled_volume.is_finite() {
                return rvol_reference(volume, p);
            }
            scaled_volume / sum
        };
        out_spare[i - p].write(value);
        if i + 1 < len {
            // Advance from the prior-period window [i-p, i) to [i-p+1, i+1).
            sum += volume[i];
            sum -= volume[i - p];
            if !sum.is_finite() {
                return rvol_reference(volume, p);
            }
        }
    }
    // The warm-up prefix and each result slot have been written.
    unsafe { out.set_len(len) };
    Ok(Array1::from_vec(out))
}

fn rvol_reference(volume: &[f64], p: usize) -> Result<Array1<f64>> {
    let mut out = Vec::with_capacity(volume.len());
    out.resize(p, f64::NAN);
    for i in p..volume.len() {
        let average = volume[i - p..i].iter().sum::<f64>() / p as f64;
        out.push(if average == 0.0 {
            0.0
        } else {
            volume[i] / average
        });
    }
    Ok(Array1::from_vec(out))
}

pub fn smi(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    p: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> Result<SmiResult> {
    let len = same_len("high, low, close", &[high, low, close])?;
    period("timeperiod", p, 2)?;
    period("fastperiod", fast, 2)?;
    period("slowperiod", slow, 2)?;
    period("signalperiod", signal, 2)?;
    validate_input(len, p + slow + fast + signal - 3)?;
    if crate::math::leading_warmup(high) == 0 && crate::math::leading_warmup(low) == 0 {
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("fma") {
            let result = unsafe {
                if len >= 4_096 && p <= 64 {
                    smi_finite_fused_fma::<true>(high, low, close, p, fast, slow, signal)
                } else {
                    smi_finite_fused_fma::<false>(high, low, close, p, fast, slow, signal)
                }
            };
            if let Some(result) = result {
                return Ok(result);
            }
        }
        if let Some(result) = smi_finite_fused_scalar(high, low, close, p, fast, slow, signal) {
            return Ok(result);
        }
    }
    let (hi, lo) = rolling_minmax(high, low, p);
    const UNINIT_OUTPUT_THRESHOLD: usize = 16_384;
    let use_uninit = len >= UNINIT_OUTPUT_THRESHOLD;
    let mut n = if use_uninit {
        crate::utils::uninit_output(len)
    } else {
        vec![f64::NAN; len]
    };
    let mut den = if use_uninit {
        crate::utils::uninit_output(len)
    } else {
        vec![f64::NAN; len]
    };
    if use_uninit {
        n[..p - 1].fill(f64::NAN);
        den[..p - 1].fill(f64::NAN);
    }
    for i in p - 1..len {
        n[i] = close[i] - (hi[i] + lo[i]) * 0.5;
        den[i] = hi[i] - lo[i];
    }
    let ns = ema(&n[p - 1..], slow)?;
    let ds = ema(&den[p - 1..], slow)?;
    // EMA outputs are already contiguous; borrow their tails instead of
    // cloning both complete intermediate arrays into temporary Vecs.
    let nf = ema(
        &ns.as_slice().expect("EMA output is contiguous")[slow - 1..],
        fast,
    )?;
    let df = ema(
        &ds.as_slice().expect("EMA output is contiguous")[slow - 1..],
        fast,
    )?;
    let base = p - 1 + slow - 1 + fast - 1;
    let mut raw = if use_uninit {
        crate::utils::uninit_output(len)
    } else {
        vec![f64::NAN; len]
    };
    if use_uninit {
        raw[..base].fill(f64::NAN);
    }
    for i in fast - 1..nf.len() {
        let idx = base + i - (fast - 1);
        if idx >= len {
            break;
        }
        let denom = df[i] * 0.5;
        raw[idx] = if denom == 0.0 {
            0.0
        } else {
            100.0 * nf[i] / denom
        };
    }
    let sig = ema(&raw[base..], signal)?;
    let mut smi = if use_uninit {
        Array1::from(crate::utils::uninit_output(len))
    } else {
        init_output(len)
    };
    let mut line = if use_uninit {
        Array1::from(crate::utils::uninit_output(len))
    } else {
        init_output(len)
    };
    if use_uninit {
        let valid_start = base + signal - 1;
        smi.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
        line.as_slice_mut().unwrap()[..valid_start].fill(f64::NAN);
    }
    for i in signal - 1..sig.len() {
        let idx = base + i;
        if idx < len {
            line[idx] = sig[i];
            smi[idx] = raw[idx];
        }
    }
    Ok(SmiResult {
        smi,
        smisignal: line,
    })
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn smi_finite_fused_fma<const MASKED_RING: bool>(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    p: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<SmiResult> {
    let len = close.len();
    let base = p - 1 + slow - 1 + fast - 1;
    let valid_start = base + signal - 1;
    let mut smi = crate::utils::uninit_output(len);
    let mut smisignal = crate::utils::uninit_output(len);
    smi[..valid_start].fill(f64::NAN);
    smisignal[..valid_start].fill(f64::NAN);

    let alpha_slow = crate::utils::smoothing_factor(slow);
    let alpha_fast = crate::utils::smoothing_factor(fast);
    let alpha_signal = crate::utils::smoothing_factor(signal);
    let decay_slow = 1.0 - alpha_slow;
    let decay_fast = 1.0 - alpha_fast;
    let decay_signal = 1.0 - alpha_signal;
    let mut slow_count = 0usize;
    let mut slow_seed_n = 0.0;
    let mut slow_seed_d = 0.0;
    let mut fast_count = 0usize;
    let mut fast_seed_n = 0.0;
    let mut fast_seed_d = 0.0;
    let mut signal_count = 0usize;
    let mut signal_seed = 0.0;
    let mut slow_n = 0.0;
    let mut slow_d = 0.0;
    let mut fast_n = 0.0;
    let mut fast_d = 0.0;
    let mut signal_value = 0.0;
    let mut valid = true;

    let queue_capacity = if MASKED_RING {
        (p + 1).next_power_of_two()
    } else {
        p + 1
    };
    let queue_mask = queue_capacity - 1;
    let mut high_queue = vec![0usize; queue_capacity];
    let mut low_queue = vec![0usize; queue_capacity];
    let mut high_head = 0usize;
    let mut low_head = 0usize;
    let mut high_count = 0usize;
    let mut low_count = 0usize;

    for i in 0..len {
        let high_value = high[i];
        if !high_value.is_nan() {
            while high_count > 0 {
                let back = high_head + high_count - 1;
                let back_slot = if MASKED_RING {
                    back & queue_mask
                } else if back >= queue_capacity {
                    back - queue_capacity
                } else {
                    back
                };
                if high[high_queue[back_slot]] <= high_value {
                    high_count -= 1;
                } else {
                    break;
                }
            }
            let tail = high_head + high_count;
            let tail_slot = if MASKED_RING {
                tail & queue_mask
            } else if tail >= queue_capacity {
                tail - queue_capacity
            } else {
                tail
            };
            high_queue[tail_slot] = i;
            high_count += 1;
        }

        let low_value = low[i];
        if !low_value.is_nan() {
            while low_count > 0 {
                let back = low_head + low_count - 1;
                let back_slot = if MASKED_RING {
                    back & queue_mask
                } else if back >= queue_capacity {
                    back - queue_capacity
                } else {
                    back
                };
                if low[low_queue[back_slot]] >= low_value {
                    low_count -= 1;
                } else {
                    break;
                }
            }
            let tail = low_head + low_count;
            let tail_slot = if MASKED_RING {
                tail & queue_mask
            } else if tail >= queue_capacity {
                tail - queue_capacity
            } else {
                tail
            };
            low_queue[tail_slot] = i;
            low_count += 1;
        }

        while high_count > 0 {
            let head_slot = if MASKED_RING {
                high_head & queue_mask
            } else {
                high_head
            };
            if high_queue[head_slot] + p <= i {
                high_head += 1;
                if !MASKED_RING && high_head == queue_capacity {
                    high_head = 0;
                }
                high_count -= 1;
            } else {
                break;
            }
        }
        while low_count > 0 {
            let head_slot = if MASKED_RING {
                low_head & queue_mask
            } else {
                low_head
            };
            if low_queue[head_slot] + p <= i {
                low_head += 1;
                if !MASKED_RING && low_head == queue_capacity {
                    low_head = 0;
                }
                low_count -= 1;
            } else {
                break;
            }
        }

        if i + 1 < p {
            continue;
        }
        let highest = if high_count == 0 {
            f64::NAN
        } else {
            high[high_queue[if MASKED_RING {
                high_head & queue_mask
            } else {
                high_head
            }]]
        };
        let lowest = if low_count == 0 {
            f64::NAN
        } else {
            low[low_queue[if MASKED_RING {
                low_head & queue_mask
            } else {
                low_head
            }]]
        };
        if !valid {
            continue;
        }

        let numerator = close[i] - (highest + lowest) * 0.5;
        let denominator = highest - lowest;
        if !numerator.is_finite() || !denominator.is_finite() {
            valid = false;
            continue;
        }

        let (slow_n_value, slow_d_value) = if slow_count < slow {
            slow_seed_n += numerator;
            slow_seed_d += denominator;
            slow_count += 1;
            if slow_count < slow {
                continue;
            }
            slow_n = slow_seed_n / slow as f64;
            slow_d = slow_seed_d / slow as f64;
            if !slow_n.is_finite() || !slow_d.is_finite() {
                valid = false;
                continue;
            }
            (slow_n, slow_d)
        } else {
            slow_n = slow_n.mul_add(decay_slow, numerator * alpha_slow);
            slow_d = slow_d.mul_add(decay_slow, denominator * alpha_slow);
            if !slow_n.is_finite() || !slow_d.is_finite() {
                valid = false;
                continue;
            }
            (slow_n, slow_d)
        };

        let (fast_n_value, fast_d_value) = if fast_count < fast {
            fast_seed_n += slow_n_value;
            fast_seed_d += slow_d_value;
            fast_count += 1;
            if fast_count < fast {
                continue;
            }
            fast_n = fast_seed_n / fast as f64;
            fast_d = fast_seed_d / fast as f64;
            (fast_n, fast_d)
        } else {
            fast_n = fast_n.mul_add(decay_fast, slow_n_value * alpha_fast);
            fast_d = fast_d.mul_add(decay_fast, slow_d_value * alpha_fast);
            (fast_n, fast_d)
        };

        let denom = fast_d_value * 0.5;
        let raw = if denom == 0.0 {
            0.0
        } else {
            100.0 * fast_n_value / denom
        };
        if !raw.is_finite() {
            valid = false;
            continue;
        }

        if signal_count < signal {
            signal_seed += raw;
            signal_count += 1;
            if signal_count < signal {
                continue;
            }
            signal_value = signal_seed / signal as f64;
        } else {
            signal_value = signal_value.mul_add(decay_signal, raw * alpha_signal);
        }
        smi[i] = raw;
        smisignal[i] = signal_value;
    }

    if !valid {
        return None;
    }
    Some(SmiResult {
        smi: Array1::from_vec(smi),
        smisignal: Array1::from_vec(smisignal),
    })
}

/// Scalar fused fallback for CPUs without the FMA target feature.
fn smi_finite_fused_scalar(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    p: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<SmiResult> {
    let len = close.len();
    let base = p - 1 + slow - 1 + fast - 1;
    let valid_start = base + signal - 1;
    let mut smi = crate::utils::uninit_output(len);
    let mut smisignal = crate::utils::uninit_output(len);
    smi[..valid_start].fill(f64::NAN);
    smisignal[..valid_start].fill(f64::NAN);

    let alpha_slow = crate::utils::smoothing_factor(slow);
    let alpha_fast = crate::utils::smoothing_factor(fast);
    let alpha_signal = crate::utils::smoothing_factor(signal);
    let mut slow_count = 0usize;
    let mut slow_seed_n = 0.0;
    let mut slow_seed_d = 0.0;
    let mut fast_count = 0usize;
    let mut fast_seed_n = 0.0;
    let mut fast_seed_d = 0.0;
    let mut signal_count = 0usize;
    let mut signal_seed = 0.0;
    let mut slow_n = 0.0;
    let mut slow_d = 0.0;
    let mut fast_n = 0.0;
    let mut fast_d = 0.0;
    let mut signal_value = 0.0;
    let mut valid = true;

    crate::math::statistics::rolling_minmax_visit(high, low, p, |i, highest, lowest| {
        if !valid {
            return;
        }

        let numerator = close[i] - (highest + lowest) * 0.5;
        let denominator = highest - lowest;
        if !numerator.is_finite() || !denominator.is_finite() {
            valid = false;
            return;
        }

        let (slow_n_value, slow_d_value) = if slow_count < slow {
            slow_seed_n += numerator;
            slow_seed_d += denominator;
            slow_count += 1;
            if slow_count < slow {
                return;
            }
            slow_n = slow_seed_n / slow as f64;
            slow_d = slow_seed_d / slow as f64;
            if !slow_n.is_finite() || !slow_d.is_finite() {
                valid = false;
                return;
            }
            (slow_n, slow_d)
        } else {
            slow_n = (numerator - slow_n) * alpha_slow + slow_n;
            slow_d = (denominator - slow_d) * alpha_slow + slow_d;
            if !slow_n.is_finite() || !slow_d.is_finite() {
                valid = false;
                return;
            }
            (slow_n, slow_d)
        };

        let (fast_n_value, fast_d_value) = if fast_count < fast {
            fast_seed_n += slow_n_value;
            fast_seed_d += slow_d_value;
            fast_count += 1;
            if fast_count < fast {
                return;
            }
            fast_n = fast_seed_n / fast as f64;
            fast_d = fast_seed_d / fast as f64;
            (fast_n, fast_d)
        } else {
            fast_n = (slow_n_value - fast_n) * alpha_fast + fast_n;
            fast_d = (slow_d_value - fast_d) * alpha_fast + fast_d;
            (fast_n, fast_d)
        };

        let denom = fast_d_value * 0.5;
        let raw = if denom == 0.0 {
            0.0
        } else {
            100.0 * fast_n_value / denom
        };
        if !raw.is_finite() {
            valid = false;
            return;
        }

        if signal_count < signal {
            signal_seed += raw;
            signal_count += 1;
            if signal_count < signal {
                return;
            }
            signal_value = signal_seed / signal as f64;
        } else {
            signal_value = (raw - signal_value) * alpha_signal + signal_value;
        }
        smi[i] = raw;
        smisignal[i] = signal_value;
    });

    if !valid {
        return None;
    }
    Some(SmiResult {
        smi: Array1::from_vec(smi),
        smisignal: Array1::from_vec(smisignal),
    })
}

pub fn vhf(input: &[f64], p: usize) -> Result<Array1<f64>> {
    period("timeperiod", p, 2)?;
    validate_input(input.len(), p + 1)?;
    let mut out = init_output(input.len());
    if input.iter().any(|value| !value.is_finite()) {
        // Retain the reference behavior for missing and infinite observations;
        // the fast rolling path below is specialized for the common finite
        // market-data case.
        for i in p..input.len() {
            let w = &input[i - p + 1..=i];
            let hi = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let lo = w.iter().copied().fold(f64::INFINITY, f64::min);
            let changes = (i - p + 1..=i)
                .map(|j| (input[j] - input[j - 1]).abs())
                .sum::<f64>();
            out[i] = if changes == 0.0 {
                0.0
            } else {
                (hi - lo) / changes
            };
        }
        return Ok(out);
    }

    let highest = crate::math::statistics::rolling_max(input, p)?;
    let lowest = crate::math::statistics::rolling_min(input, p)?;
    let mut changes = input[..=p]
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .sum::<f64>();
    for i in p..input.len() {
        if i > p {
            changes += (input[i] - input[i - 1]).abs() - (input[i - p] - input[i - p - 1]).abs();
        }
        out[i] = if changes == 0.0 {
            0.0
        } else {
            (highest[i] - lowest[i]) / changes
        };
    }
    Ok(out)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn wad_delta4(high: &[f64], low: &[f64], close: &[f64], index: usize) -> [f64; 4] {
    use core::arch::x86_64::*;

    let mut deltas = [0.0; 4];
    // SAFETY: callers check AVX2 support and reserve four rows from `index`.
    unsafe {
        let previous = _mm256_loadu_pd(close.as_ptr().add(index - 1));
        let current = _mm256_loadu_pd(close.as_ptr().add(index));
        let current_high = _mm256_loadu_pd(high.as_ptr().add(index));
        let current_low = _mm256_loadu_pd(low.as_ptr().add(index));
        let rising = _mm256_cmp_pd(current, previous, _CMP_GT_OQ);
        let falling = _mm256_cmp_pd(current, previous, _CMP_LT_OQ);
        let true_low = _mm256_min_pd(current_low, previous);
        let true_high = _mm256_max_pd(current_high, previous);
        let rising_delta = _mm256_and_pd(_mm256_sub_pd(current, true_low), rising);
        let falling_delta = _mm256_and_pd(_mm256_sub_pd(current, true_high), falling);
        let delta = _mm256_add_pd(rising_delta, falling_delta);
        _mm256_storeu_pd(deltas.as_mut_ptr(), delta);
    }
    deltas
}

/// WAD kernel: compute four bar deltas at once, then accumulate those deltas
/// in scalar order so the recurrence remains bit-identical.
fn wad_avx2_ordered(high: &[f64], low: &[f64], close: &[f64]) -> Option<Array1<f64>> {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        if close.len() < 65_536 || !std::arch::is_x86_feature_detected!("avx2") {
            return None;
        }
        // SAFETY: AVX2 support is checked above. Moving the loop into one
        // target-feature function lets the compiler inline `wad_delta4` and
        // avoids a feature-call boundary for every four output rows.
        return Some(unsafe { wad_avx2_ordered_body(high, low, close) });
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        let _ = (high, low, close);
        None
    }
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn wad_avx2_ordered_body(high: &[f64], low: &[f64], close: &[f64]) -> Array1<f64> {
    let len = close.len();
    let mut output = crate::utils::uninit_output(len);
    output[0] = f64::NAN;
    let mut sum = 0.0;
    let mut index = 1usize;
    while index + 4 <= len {
        // SAFETY: this function is entered only after AVX2 runtime detection.
        let deltas = unsafe { wad_delta4(high, low, close, index) };
        for (offset, delta) in deltas.into_iter().enumerate() {
            sum += delta;
            output[index + offset] = sum;
        }
        index += 4;
    }
    while index < len {
        let previous = close[index - 1];
        let current = close[index];
        if current > previous {
            sum += current - low[index].min(previous);
        } else if current < previous {
            sum += current - high[index].max(previous);
        }
        output[index] = sum;
        index += 1;
    }
    Array1::from_vec(output)
}

pub fn wad(high: &[f64], low: &[f64], close: &[f64]) -> Result<Array1<f64>> {
    let len = same_len("high, low, close", &[high, low, close])?;
    validate_input(len, 1)?;
    if let Some(output) = wad_avx2_ordered(high, low, close) {
        return Ok(output);
    }
    // The recurrence writes every slot after the first warm-up value. Use raw
    // aligned pointers and four-way unrolling to keep the branchy price
    // comparisons and dependent accumulator from carrying iterator state.
    let mut out = crate::utils::uninit_output(len);
    out[0] = f64::NAN;
    let mut sum = 0.0;
    let (close_ptr, high_ptr, low_ptr, output_ptr) = (
        close.as_ptr(),
        high.as_ptr(),
        low.as_ptr(),
        out.as_mut_ptr(),
    );
    macro_rules! update_bar {
        ($index:expr) => {{
            let previous = unsafe { *close_ptr.add($index - 1) };
            let current = unsafe { *close_ptr.add($index) };
            let current_high = unsafe { *high_ptr.add($index) };
            let current_low = unsafe { *low_ptr.add($index) };
            if current > previous {
                let true_low = current_low.min(previous);
                sum += current - true_low;
            } else if current < previous {
                let true_high = current_high.max(previous);
                sum += current - true_high;
            }
            unsafe { output_ptr.add($index).write(sum) };
        }};
    }
    let unrolled_end = len.saturating_sub(3);
    let mut index = 1usize;
    while index < unrolled_end {
        update_bar!(index);
        update_bar!(index + 1);
        update_bar!(index + 2);
        update_bar!(index + 3);
        index += 4;
    }
    while index < len {
        update_bar!(index);
        index += 1;
    }
    Ok(Array1::from_vec(out))
}

#[cfg(test)]
mod cvi_ring_tests {
    use super::*;

    #[test]
    fn fused_cvi_ring_matches_ema_roc_at_stack_heap_and_unit_periods() {
        let high: Vec<f64> = (0..160)
            .map(|i| 100.0 + (i as f64 * 0.13).sin() * 4.0 + i as f64 * 0.01)
            .collect();
        let low: Vec<f64> = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.5 - (i as f64 * 0.07).cos().abs())
            .collect();

        for (period, roc_period) in [(2, 1), (3, 32), (3, 33)] {
            let ranges: Vec<f64> = high.iter().zip(&low).map(|(h, l)| h - l).collect();
            let averages = ema(&ranges, period).unwrap();
            let actual = cvi(&high, &low, period, roc_period).unwrap();
            let first_output = period - 1 + roc_period;

            assert!(actual.as_slice().unwrap()[..first_output]
                .iter()
                .all(|value| value.is_nan()));
            for i in first_output..high.len() {
                let previous = averages[i - roc_period];
                let expected = 100.0 * (averages[i] - previous) / previous;
                assert!(
                    (actual[i] - expected).abs() <= 1e-12,
                    "period={period} roc_period={roc_period} index={i}: {} != {expected}",
                    actual[i]
                );
            }
        }
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    #[test]
    fn avx2_cvi_prefix_scan_matches_scalar_and_falls_back_on_nonfinite() {
        if !std::is_x86_feature_detected!("avx2") {
            return;
        }
        let len = 65_539;
        let high: Vec<f64> = (0..len)
            .map(|i| 100.0 + (i as f64 * 0.13).sin() * 4.0 + i as f64 * 0.000_03)
            .collect();
        let low: Vec<f64> = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.5 - (i as f64 * 0.07).cos().abs())
            .collect();
        let actual = unsafe { cvi_fused_avx2_default::<false>(&high, &low) }.unwrap();
        let expected = cvi_fused(&high, &low, 10, 10).unwrap();
        for (index, (&actual, &expected)) in actual.iter().zip(expected.iter()).enumerate() {
            if expected.is_nan() {
                assert!(actual.is_nan(), "index={index}");
            } else {
                let tolerance = expected.abs().max(1.0) * 1e-11;
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "index={index}, actual={actual}, expected={expected}"
                );
            }
        }

        let mut high_with_nan = high;
        high_with_nan[32_768] = f64::NAN;
        assert!(unsafe { cvi_fused_avx2_default::<false>(&high_with_nan, &low) }.is_err());
    }
}

#[cfg(test)]
mod nan_safety_tests {
    use super::*;

    #[test]
    fn eri_streaming_validation_reports_first_non_finite_close_index() {
        let len = 512;
        let high = (0..len).map(|i| 100.0 + i as f64).collect::<Vec<_>>();
        let low = high.iter().map(|value| value - 1.0).collect::<Vec<_>>();
        let base_close = high.iter().map(|value| value - 0.5).collect::<Vec<_>>();

        for index in [1, 5, 12, 13, 260, len - 1] {
            let mut close = base_close.clone();
            close[index] = if index % 2 == 0 {
                f64::INFINITY
            } else {
                f64::NAN
            };
            let error = eri(&high, &low, &close, 13).unwrap_err().to_string();
            assert!(
                error.contains(&format!("non-finite value at index {index}")),
                "unexpected ERI error for index {index}: {error}"
            );
        }
    }

    #[test]
    fn marketfi_vector_path_preserves_zero_volume_and_nan_rows() {
        let high = [10.0, f64::NAN, 12.0, 13.0, 18.0];
        let low = [8.0, f64::NAN, 10.0, 13.0, 16.0];
        let volume = [2.0, 0.0, 1.0, 0.0, 2.0];
        let actual = marketfi(&high, &low, &volume).unwrap();
        let expected = [1.0, 0.0, 2.0, 0.0, 1.0];
        for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(actual, expected, "index={index}");
        }
    }

    #[test]
    fn wad_output_matches_initialized_reference() {
        let mut high: Vec<f64> = (0..257)
            .map(|i| 100.0 + (i as f64 * 0.17).sin() * 3.0)
            .collect();
        let low: Vec<f64> = high.iter().map(|value| value - 0.5).collect();
        let mut close: Vec<f64> = high
            .iter()
            .enumerate()
            .map(|(i, value)| value + (i as f64 * 0.11).cos() * 0.3)
            .collect();
        high[91] = f64::NAN;
        close[137] = f64::NAN;

        let actual = wad(&high, &low, &close).unwrap();
        let mut expected = init_output(high.len());
        let mut sum = 0.0;
        for i in 1..high.len() {
            let prev = close[i - 1];
            let tr_hi = high[i].max(prev);
            let tr_lo = low[i].min(prev);
            if close[i] > prev {
                sum += close[i] - tr_lo;
            } else if close[i] < prev {
                sum += close[i] - tr_hi;
            }
            expected[i] = sum;
        }

        for (actual, expected) in actual.iter().zip(expected.iter()) {
            if expected.is_nan() {
                assert!(actual.is_nan());
            } else {
                assert_eq!(actual.to_bits(), expected.to_bits());
            }
        }
    }

    #[test]
    fn wad_ordered_avx2_path_matches_scalar_reference() {
        let len = 65_539;
        let mut high: Vec<f64> = (0..len)
            .map(|i| 100.0 + (i as f64 * 0.17).sin() * 3.0)
            .collect();
        let mut low: Vec<f64> = high.iter().map(|value| value - 0.5).collect();
        let mut close: Vec<f64> = high
            .iter()
            .enumerate()
            .map(|(i, value)| value + (i as f64 * 0.11).cos() * 0.3)
            .collect();
        high[91] = f64::NAN;
        low[92] = f64::NAN;
        close[137] = f64::NAN;

        let actual = wad(&high, &low, &close).unwrap();
        let mut expected = vec![f64::NAN; len];
        let mut sum = 0.0;
        for i in 1..len {
            let previous = close[i - 1];
            if close[i] > previous {
                sum += close[i] - low[i].min(previous);
            } else if close[i] < previous {
                sum += close[i] - high[i].max(previous);
            }
            expected[i] = sum;
        }
        for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
            if expected.is_nan() {
                assert!(actual.is_nan(), "index={index}");
            } else {
                assert_eq!(actual.to_bits(), expected.to_bits(), "index={index}");
            }
        }
    }

    #[test]
    fn adr_fused_loop_matches_materialized_reference() {
        let high = (0..257)
            .map(|i| 100.0 + (i as f64 * 0.19).sin() * 4.0 + i as f64 * 0.03)
            .collect::<Vec<_>>();
        let low = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.2 - (i as f64 * 0.07).cos().abs())
            .collect::<Vec<_>>();

        for p in [1, 2, 14, 127, high.len()] {
            let actual = adr(&high, &low, p).unwrap();
            let range = high
                .iter()
                .zip(&low)
                .map(|(h, l)| h - l)
                .collect::<Vec<_>>();
            let expected = rolling_sum(&range, p)
                .into_iter()
                .map(|value| {
                    if value.is_nan() {
                        value
                    } else {
                        value / p as f64
                    }
                })
                .collect::<Vec<_>>();
            for (actual, expected) in actual.iter().zip(expected) {
                if expected.is_nan() {
                    assert!(actual.is_nan());
                } else {
                    assert_eq!(actual.to_bits(), expected.to_bits());
                }
            }
        }

        let mut high_with_nan = high.clone();
        high_with_nan[40] = f64::NAN;
        let actual = adr(&high_with_nan, &low, 14).unwrap();
        let ranges = high_with_nan
            .iter()
            .zip(&low)
            .map(|(h, l)| h - l)
            .collect::<Vec<_>>();
        for (actual, expected) in actual.iter().zip(rolling_sum(&ranges, 14)) {
            if expected.is_nan() {
                assert!(actual.is_nan());
            } else {
                assert_eq!(actual.to_bits(), (expected / 14.0).to_bits());
            }
        }
    }

    #[test]
    fn adr_four_lane_scan_matches_rolling_reference_and_nan_mask() {
        let len = 65_537;
        let mut high = (0..len)
            .map(|i| 100.0 + (i as f64 * 0.19).sin() * 4.0 + i as f64 * 0.000_03)
            .collect::<Vec<_>>();
        let low = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.2 - (i as f64 * 0.07).cos().abs())
            .collect::<Vec<_>>();
        high[32_768] = f64::NAN;

        let actual = adr(&high, &low, 14).unwrap();
        let ranges = high
            .iter()
            .zip(&low)
            .map(|(h, l)| h - l)
            .collect::<Vec<_>>();
        let expected = rolling_sum(&ranges, 14);
        for (index, (&actual, sum)) in actual.iter().zip(expected).enumerate() {
            if index < 13 || sum.is_nan() {
                assert!(actual.is_nan(), "index={index}");
            } else {
                let expected = sum / 14.0;
                let tolerance = expected.abs().max(1.0) * 1e-10;
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "index={index}, actual={actual}, expected={expected}"
                );
            }
        }
    }

    #[test]
    fn massi_incremental_window_sum_matches_recomputed_windows() {
        let high = (0..4096)
            .map(|i| 50.0 + (i as f64 * 0.013).sin() * 2.0 + i as f64 * 0.001)
            .collect::<Vec<_>>();
        let low = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.25 - (i as f64 * 0.071).cos().abs())
            .collect::<Vec<_>>();

        for (fast, slow) in [(1, 1), (1, 7), (2, 3), (5, 34), (9, 25), (31, 64)] {
            let actual = massi(&high, &low, fast, slow).unwrap();
            let range = high
                .iter()
                .zip(&low)
                .map(|(h, l)| h - l)
                .collect::<Vec<_>>();
            let first_ema = ema(&range, fast).unwrap();
            let first_ema_values = first_ema.to_vec();
            let second_ema = ema(&first_ema_values[fast - 1..], fast).unwrap();
            let first = 2 * (fast - 1) + slow - 1;
            for index in first..high.len() {
                let start = index + 1 - slow;
                let expected = (start..=index)
                    .map(|j| first_ema[j] / second_ema[j - (fast - 1)])
                    .sum::<f64>();
                assert!(
                    (actual[index] - expected).abs() <= 1e-10,
                    "fast={fast}, slow={slow}, i={index}, actual={}, expected={expected}",
                    actual[index]
                );
            }
        }

        let flat = vec![100.0; 128];
        for value in massi(&flat, &flat, 9, 25).unwrap().iter().skip(41) {
            assert_eq!(*value, 25.0);
        }
    }

    #[test]
    fn ac_fused_kernel_matches_materialized_composition() {
        let high = (0..2048)
            .map(|i| 100.0 + (i as f64 * 0.017).sin() + i as f64 * 0.002)
            .collect::<Vec<_>>();
        let low = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.5 - (i as f64 * 0.031).cos().abs())
            .collect::<Vec<_>>();
        let median = high
            .iter()
            .zip(&low)
            .map(|(h, l)| (h + l) / 2.0)
            .collect::<Vec<_>>();
        for (fast, slow, signal) in [(2, 5, 2), (5, 34, 5), (40, 10, 7), (80, 65, 40)] {
            let actual = ac(&high, &low, fast, slow, signal).unwrap();
            let fast_sum = rolling_sum(&median, fast);
            let slow_sum = rolling_sum(&median, slow);
            let mut oscillator = vec![f64::NAN; high.len()];
            for i in 0..high.len() {
                oscillator[i] = fast_sum[i] / fast as f64 - slow_sum[i] / slow as f64;
            }
            let first = slow.max(fast) - 1 + signal - 1;
            for i in first..high.len() {
                let expected = oscillator[i]
                    - oscillator[i + 1 - signal..=i].iter().sum::<f64>() / signal as f64;
                assert!(
                    (actual[i] - expected).abs() <= 1e-10,
                    "fast={fast}, slow={slow}, signal={signal}, i={i}"
                );
            }
        }
    }

    #[test]
    fn fractal_prefix_initialization_matches_window_reference() {
        let high = (0..1024)
            .map(|i| 100.0 + (i as f64 * 0.037).sin() * 7.0 + (i % 13) as f64 * 0.01)
            .collect::<Vec<_>>();
        let low = high
            .iter()
            .enumerate()
            .map(|(i, value)| value - 0.2 - (i as f64 * 0.019).cos().abs())
            .collect::<Vec<_>>();
        for (left, right) in [(1, 1), (2, 2), (4, 3), (20, 20), (64, 32)] {
            let actual = fractal(&high, &low, left, right).unwrap();
            let (integer_high, integer_low) = fractal_i32(&high, &low, left, right).unwrap();
            for i in 0..high.len() {
                assert_eq!(
                    integer_high[i],
                    if actual.swinghigh[i].is_finite() {
                        actual.swinghigh[i] as i32
                    } else {
                        0
                    }
                );
                assert_eq!(
                    integer_low[i],
                    if actual.swinglow[i].is_finite() {
                        actual.swinglow[i] as i32
                    } else {
                        0
                    }
                );
            }
            let first = left + right;
            assert!(actual.swinghigh.as_slice().unwrap()[..first]
                .iter()
                .all(|value| value.is_nan()));
            assert!(actual.swinglow.as_slice().unwrap()[..first]
                .iter()
                .all(|value| value.is_nan()));
            for i in first..high.len() {
                let pivot = i - right;
                let mut highest = f64::NEG_INFINITY;
                let mut lowest = f64::INFINITY;
                for j in i - left - right..=i {
                    if j != pivot {
                        highest = highest.max(high[j]);
                        lowest = lowest.min(low[j]);
                    }
                }
                assert_eq!(
                    actual.swinghigh[i],
                    if high[pivot] > highest { 100.0 } else { 0.0 }
                );
                assert_eq!(
                    actual.swinglow[i],
                    if low[pivot] < lowest { 100.0 } else { 0.0 }
                );
            }
        }

        let mut high_with_nan = high.clone();
        let mut low_with_nan = low.clone();
        for index in [17, 64, 255, 511, 900] {
            high_with_nan[index] = f64::NAN;
            low_with_nan[index] = f64::NAN;
        }
        let (left, right) = (20, 20);
        let actual = fractal(&high_with_nan, &low_with_nan, left, right).unwrap();
        for i in left + right..high.len() {
            let pivot = i - right;
            let mut highest = f64::NEG_INFINITY;
            let mut lowest = f64::INFINITY;
            for j in i - left - right..=i {
                if j != pivot {
                    highest = highest.max(high_with_nan[j]);
                    lowest = lowest.min(low_with_nan[j]);
                }
            }
            assert_eq!(
                actual.swinghigh[i],
                if high_with_nan[pivot] > highest {
                    100.0
                } else {
                    0.0
                }
            );
            assert_eq!(
                actual.swinglow[i],
                if low_with_nan[pivot] < lowest {
                    100.0
                } else {
                    0.0
                }
            );
        }
    }

    #[test]
    fn cmou_rolling_path_matches_window_definition() {
        // Exercise the long-series AVX2 path for the standard 14-period case.
        let input = (0..32_768)
            .map(|i| (i as f64 * 0.013).sin() * 20.0 + (i as f64 * 0.071).cos())
            .collect::<Vec<_>>();
        for p in [2, 3, 14, 30, 127] {
            let actual = cmou(&input, p).unwrap();
            for i in p..input.len() {
                let mut up = 0.0;
                let mut down = 0.0;
                for j in i - p + 1..=i {
                    let change = input[j] - input[j - 1];
                    if change > 0.0 {
                        up += change;
                    } else {
                        down -= change;
                    }
                }
                let denominator = up + down;
                let expected = if denominator == 0.0 {
                    0.0
                } else {
                    100.0 * (up - down) / denominator
                };
                assert!((actual[i] - expected).abs() <= 1e-9, "p={p}, i={i}");
            }
        }
    }

    #[test]
    fn cmou_rejects_period_below_talib_minimum() {
        assert!(cmou(&[1.0, 2.0], 1).is_err());
    }

    #[test]
    fn cmou_non_finite_input_retains_window_recovery_behavior() {
        let input = [1.0, 2.0, f64::NAN, 4.0, 5.0, 6.0, 5.0, 4.0];
        let actual = cmou(&input, 2).unwrap();
        assert!(actual[2].is_nan());
        assert!(actual[3].is_nan());
        assert!(actual[4].is_nan());
        assert_eq!(actual[5], 100.0);
        assert_eq!(actual[6], 0.0);
        assert_eq!(actual[7], -100.0);
    }

    #[test]
    fn rvol_rolling_sum_matches_window_reference() {
        let input = (0..4096)
            .map(|i| 10_000.0 + (i as f64 * 0.17).sin() * 3_000.0 + i as f64)
            .collect::<Vec<_>>();
        for p in [1, 2, 20, 127] {
            let actual = rvol(&input, p).unwrap();
            for i in p..input.len() {
                let average = input[i - p..i].iter().sum::<f64>() / p as f64;
                let expected = if average == 0.0 {
                    0.0
                } else {
                    input[i] / average
                };
                assert!((actual[i] - expected).abs() <= 1e-10, "p={p}, i={i}");
            }
        }
    }

    #[test]
    fn rvol_non_finite_and_zero_windows_keep_reference_behavior() {
        let input = [0.0, 0.0, 2.0, f64::NAN, 4.0, 5.0, 6.0, 7.0];
        let actual = rvol(&input, 2).unwrap();
        assert_eq!(actual[2], 0.0);
        assert!(actual[3].is_nan());
        assert!(actual[4].is_nan());
        assert!(actual[5].is_nan());
        assert!((actual[6] - 6.0 / 4.5).abs() <= f64::EPSILON);
        assert!((actual[7] - 7.0 / 5.5).abs() <= f64::EPSILON);
    }

    #[test]
    fn rvi_rolling_variance_matches_materialized_reference() {
        for len in [1_000, 4_096] {
            let input = (0..len)
                .map(|i| 100.0 + (i as f64 * 0.013).sin() * 4.0 + i as f64 * 0.0003)
                .collect::<Vec<_>>();
            for (period, std_period) in [(1, 2), (2, 2), (14, 10), (30, 20), (127, 63)] {
                let actual = rvi_profile(&input, period, std_period).unwrap();
                let expected = rvi_profile_reference(&input, period, std_period).unwrap();
                for (index, (&actual, &expected)) in actual.iter().zip(expected.iter()).enumerate()
                {
                    if expected.is_nan() {
                        assert!(
                            actual.is_nan(),
                            "len={len}, period={period}, std={std_period}, i={index}"
                        );
                    } else {
                        let error = (actual - expected).abs();
                        assert!(
                            error <= 1e-8,
                            "len={len}, period={period}, std={std_period}, i={index}, error={error}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn rvi_non_finite_values_keep_reference_behavior() {
        let input = [10.0, 11.0, f64::NAN, 13.0, 12.0, 14.0, 15.0, 13.0];
        let actual = rvi_profile(&input, 2, 2).unwrap();
        let expected = rvi_profile_reference(&input, 2, 2).unwrap();
        for (&actual, &expected) in actual.iter().zip(expected.iter()) {
            assert!(actual.is_nan() && expected.is_nan() || actual == expected);
        }

        let mut long_input = (0..4_096)
            .map(|i| 100.0 + (i as f64 * 0.017).sin() * 3.0)
            .collect::<Vec<_>>();
        long_input[2_048] = f64::NAN;
        let actual = rvi_profile(&long_input, 14, 10).unwrap();
        let expected = rvi_profile_reference(&long_input, 14, 10).unwrap();
        for (&actual, &expected) in actual.iter().zip(expected.iter()) {
            assert!(actual.is_nan() && expected.is_nan() || (actual - expected).abs() <= 1e-8);
        }
    }

    #[test]
    fn percentile_does_not_panic_on_nan_input() {
        // Regression: the window sort used `partial_cmp(...).unwrap()`, which
        // panics when the input contains NaN. It now uses `total_cmp`.
        let input = [1.0, 2.0, f64::NAN, 4.0, 5.0, 6.0, 7.0];
        let out = percentile(&input, 3, 50.0).expect("percentile must not panic on NaN");
        assert_eq!(out.len(), input.len());
    }

    #[test]
    fn percentile_selection_matches_sorted_rank_for_all_ranks() {
        let input = (0..257)
            .map(|i| ((i * 37 % 101) as f64 - 50.0) / 7.0)
            .collect::<Vec<_>>();
        for p in [2, 7, 30, 64] {
            for pct in [0.0, 1.0, 25.0, 50.0, 99.0, 100.0] {
                let actual = percentile(&input, p, pct).unwrap();
                let rank = ((pct * p as f64 / 100.0).ceil() as usize).clamp(1, p);
                for i in p - 1..input.len() {
                    let mut sorted = input[i + 1 - p..=i].to_vec();
                    sorted.sort_by(f64::total_cmp);
                    assert_eq!(actual[i], sorted[rank - 1], "p={p}, pct={pct}, i={i}");
                }
            }
        }
    }

    #[test]
    fn vhf_linear_rolling_path_matches_window_definition() {
        let input = (0..512)
            .map(|i| (i as f64 * 0.17).sin() * 3.0 + i as f64 * 0.01)
            .collect::<Vec<_>>();
        for p in [2, 3, 14, 28, 127] {
            let actual = vhf(&input, p).unwrap();
            for i in p..input.len() {
                let window = &input[i + 1 - p..=i];
                let highest = window.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let lowest = window.iter().copied().fold(f64::INFINITY, f64::min);
                let changes = (i + 1 - p..=i)
                    .map(|j| (input[j] - input[j - 1]).abs())
                    .sum::<f64>();
                let expected = if changes == 0.0 {
                    0.0
                } else {
                    (highest - lowest) / changes
                };
                assert!((actual[i] - expected).abs() <= 1e-12);
            }
        }
    }

    #[test]
    fn vhf_non_finite_input_retains_reference_recovery_behavior() {
        let input = [1.0, 2.0, 3.0, f64::NAN, 5.0, 6.0, 7.0, 8.0];
        let actual = vhf(&input, 3).unwrap();
        assert!(actual[3].is_nan());
        assert!(actual[4].is_nan());
        assert!(actual[5].is_nan());
        assert!(actual[6].is_nan());
        assert!((actual[7] - 2.0 / 3.0).abs() < f64::EPSILON);
    }
}
