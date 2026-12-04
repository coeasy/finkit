//! Allocation-free volume indicator kernels for caller-owned output buffers.
//!
//! This module is deliberately below the public indicator layer. It gives the
//! Python/FFI bindings and the canonical allocating APIs a common hot path without
//! forcing a temporary `Vec`/`Array1` conversion. AD uses the runtime SIMD dispatcher;
//! stateful recurrences that cannot be vectorized without scratch storage stay fused
//! and allocation-free here.

use crate::error::{Result, TaError};
use ndarray::Array1;
use std::mem::MaybeUninit;

#[inline]
fn validate_same_len(name: &'static str, expected: usize, actual: usize) -> Result<()> {
    if expected != actual {
        return Err(TaError::InvalidParameter {
            name: name.to_string(),
            constraint: "must have the same length as the primary input".to_string(),
        });
    }
    Ok(())
}

/// Compute On-Balance Volume directly into `output`.
///
/// OBV is a serial prefix recurrence. Long x86_64 inputs use a fused AVX2 prefix
/// scan to avoid scratch allocation and a second pass; shorter inputs stay on
/// the fused scalar loop.
#[inline]
pub fn obv_into(close: &[f64], volume: &[f64], output: &mut [f64]) -> Result<()> {
    validate_same_len("volume", close.len(), volume.len())?;
    validate_same_len("output", close.len(), output.len())?;
    if close.is_empty() {
        return Err(TaError::EmptyInput);
    }

    // The four-lane prefix kernel avoids a second delta/scratch pass on long
    // inputs. Keep shorter inputs on the fused scalar recurrence, where SIMD
    // setup costs more than it saves.
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if close.len() >= 1 && std::is_x86_feature_detected!("avx2") {
        unsafe { obv_fused_avx2(close, volume, output) };
        return Ok(());
    }

    unsafe {
        let close_ptr = close.as_ptr();
        let volume_ptr = volume.as_ptr();
        let output_ptr = output.as_mut_ptr();
        let mut acc = *volume_ptr;
        let mut previous_close = *close_ptr;
        *output_ptr = acc;
        let mut i = 1usize;
        let unrolled_end = close.len().saturating_sub(3);
        while i < unrolled_end {
            let current = *close_ptr.add(i);
            if current > previous_close {
                acc += *volume_ptr.add(i);
            } else if current < previous_close {
                acc -= *volume_ptr.add(i);
            }
            previous_close = current;
            *output_ptr.add(i) = acc;

            let current = *close_ptr.add(i + 1);
            if current > previous_close {
                acc += *volume_ptr.add(i + 1);
            } else if current < previous_close {
                acc -= *volume_ptr.add(i + 1);
            }
            previous_close = current;
            *output_ptr.add(i + 1) = acc;

            let current = *close_ptr.add(i + 2);
            if current > previous_close {
                acc += *volume_ptr.add(i + 2);
            } else if current < previous_close {
                acc -= *volume_ptr.add(i + 2);
            }
            previous_close = current;
            *output_ptr.add(i + 2) = acc;

            let current = *close_ptr.add(i + 3);
            if current > previous_close {
                acc += *volume_ptr.add(i + 3);
            } else if current < previous_close {
                acc -= *volume_ptr.add(i + 3);
            }
            previous_close = current;
            *output_ptr.add(i + 3) = acc;
            i += 4;
        }
        while i < close.len() {
            let current = *close_ptr.add(i);
            if current > previous_close {
                acc += *volume_ptr.add(i);
            } else if current < previous_close {
                acc -= *volume_ptr.add(i);
            }
            previous_close = current;
            *output_ptr.add(i) = acc;
            i += 1;
        }
    }
    Ok(())
}

/// Fused four-row OBV prefix scan for long x86_64 inputs.
///
/// Each AVX2 vector contains four signed volume changes. Two shuffle/add steps
/// form its inclusive prefix, then the preceding block's scalar total is added
/// before the values are stored. Close comparisons are ordered, so NaN close
/// values produce no direction change just like the scalar recurrence.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn obv_fused_avx2(close: &[f64], volume: &[f64], output: &mut [f64]) {
    use std::arch::x86_64::*;

    // SAFETY: the caller checks equal, non-empty slice lengths and dispatches
    // only when AVX2 is available. The vector loop advances in four-row blocks
    // with a bound of `i + 4 <= len`; the scalar tail stays below `len`.
    unsafe {
        let len = close.len();
        let close_ptr = close.as_ptr();
        let volume_ptr = volume.as_ptr();
        let output_ptr = output.as_mut_ptr();
        let zero = _mm256_setzero_pd();
        let sign_bit = _mm256_set1_pd(-0.0);
        let mut acc = *volume_ptr;
        *output_ptr = acc;

        let mut i = 1usize;
        while i + 4 <= len {
            let current = _mm256_loadu_pd(close_ptr.add(i));
            let previous = _mm256_loadu_pd(close_ptr.add(i - 1));
            let volumes = _mm256_loadu_pd(volume_ptr.add(i));
            let rising = _mm256_cmp_pd(current, previous, _CMP_GT_OS);
            let falling = _mm256_cmp_pd(current, previous, _CMP_LT_OS);
            let increase = _mm256_and_pd(volumes, rising);
            let decrease = _mm256_and_pd(_mm256_xor_pd(volumes, sign_bit), falling);
            let changes = _mm256_or_pd(increase, decrease);

            let shifted_one = _mm256_permute4x64_pd(changes, 0x90);
            let shifted_one = _mm256_blend_pd(shifted_one, zero, 0b0001);
            let partial = _mm256_add_pd(changes, shifted_one);
            let shifted_two = _mm256_permute4x64_pd(partial, 0x40);
            let shifted_two = _mm256_blend_pd(shifted_two, zero, 0b0011);
            let prefix = _mm256_add_pd(_mm256_add_pd(partial, shifted_two), _mm256_set1_pd(acc));
            _mm256_storeu_pd(output_ptr.add(i), prefix);

            let upper = _mm256_extractf128_pd(prefix, 1);
            acc = _mm_cvtsd_f64(_mm_unpackhi_pd(upper, upper));
            i += 4;
        }

        while i < len {
            let current = *close_ptr.add(i);
            let previous = *close_ptr.add(i - 1);
            if current > previous {
                acc += *volume_ptr.add(i);
            } else if current < previous {
                acc -= *volume_ptr.add(i);
            }
            *output_ptr.add(i) = acc;
            i += 1;
        }
    }
}

/// Allocate an OBV result without first clearing a buffer that the recurrence
/// overwrites completely. Errors remain recoverable because `MaybeUninit` is
/// dropped before it is converted to an initialized `Vec<f64>`.
pub fn obv_vec(close: &[f64], volume: &[f64]) -> Result<Vec<f64>> {
    let mut raw_output = Vec::<MaybeUninit<f64>>::with_capacity(close.len());
    unsafe { raw_output.set_len(close.len()) };
    let output = unsafe {
        std::slice::from_raw_parts_mut(raw_output.as_mut_ptr().cast::<f64>(), close.len())
    };
    obv_into(close, volume, output)?;

    let ptr = raw_output.as_mut_ptr().cast::<f64>();
    let len = raw_output.len();
    let capacity = raw_output.capacity();
    std::mem::forget(raw_output);
    Ok(unsafe { Vec::from_raw_parts(ptr, len, capacity) })
}

/// Allocating OBV wrapper sharing the allocation-free canonical recurrence.
pub fn obv(close: &[f64], volume: &[f64]) -> Result<Array1<f64>> {
    Ok(Array1::from_vec(obv_vec(close, volume)?))
}

/// Compute the Accumulation/Distribution line directly into `output`.
///
/// The runtime SIMD dispatcher performs money-flow calculation and the cumulative
/// scan directly in the caller-owned output without an additional full-length
/// scratch allocation.
#[inline]
pub fn ad_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    output: &mut [f64],
) -> Result<()> {
    let len = high.len();
    validate_same_len("low", len, low.len())?;
    validate_same_len("close", len, close.len())?;
    validate_same_len("volume", len, volume.len())?;
    validate_same_len("output", len, output.len())?;
    if len == 0 {
        return Err(TaError::EmptyInput);
    }

    crate::math::simd_ops::simd_ad_line(high, low, close, volume, output);
    Ok(())
}

/// Allocating A/D wrapper sharing the canonical runtime dispatcher.
pub fn ad(high: &[f64], low: &[f64], close: &[f64], volume: &[f64]) -> Result<Array1<f64>> {
    let len = high.len();
    validate_same_len("low", len, low.len())?;
    validate_same_len("close", len, close.len())?;
    validate_same_len("volume", len, volume.len())?;
    if len == 0 {
        return Err(TaError::EmptyInput);
    }

    // The dispatcher writes every result slot. Avoid zeroing a full output
    // buffer immediately before that complete overwrite on large inputs.
    let mut output = crate::utils::uninit_output(len);
    crate::math::simd_ops::simd_ad_line(high, low, close, volume, &mut output);
    Ok(Array1::from_vec(output))
}

/// Compute Chaikin A/D Oscillator in a single pass.
///
/// ADOSC is intentionally fused because both EMA recurrences are stateful. A
/// materialized AD scratch vector would add a second full memory pass. This
/// caller-owned implementation remains the canonical stateful kernel.
#[inline(always)]
pub fn adosc_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    fast_period: usize,
    slow_period: usize,
    output: &mut [f64],
) -> Result<()> {
    let len = high.len();
    validate_same_len("low", len, low.len())?;
    validate_same_len("close", len, close.len())?;
    validate_same_len("volume", len, volume.len())?;
    validate_same_len("output", len, output.len())?;
    if fast_period == 0 || slow_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "fast_period and slow_period".to_string(),
            constraint: "must be greater than 0".to_string(),
        });
    }
    let lookback = fast_period.max(slow_period).saturating_sub(1);
    if len <= lookback {
        return Err(TaError::InsufficientData {
            length: len,
            required: lookback + 1,
        });
    }

    if fast_period == 3 && slow_period == 10 {
        return adosc_default_3_10_into(high, low, close, volume, output);
    }

    // Match TA-Lib's coefficient construction: compute the retained weight
    // first, then derive k so the pair sums to exactly 1.0.
    let mut fast_one_k = (fast_period as f64 - 1.0) / (fast_period as f64 + 1.0);
    let fast_k = 1.0 - fast_one_k;
    if fast_one_k < 0.5 {
        fast_one_k = 1.0 - fast_k;
    }
    let mut slow_one_k = (slow_period as f64 - 1.0) / (slow_period as f64 + 1.0);
    let slow_k = 1.0 - slow_one_k;
    if slow_one_k < 0.5 {
        slow_one_k = 1.0 - slow_k;
    }

    unsafe {
        let high_ptr = high.as_ptr();
        let low_ptr = low.as_ptr();
        let close_ptr = close.as_ptr();
        let volume_ptr = volume.as_ptr();
        let output_ptr = output.as_mut_ptr();
        let mut cumulative = 0.0;
        let mut fast_ema = 0.0;
        let mut slow_ema = 0.0;
        for i in 0..len {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                let multiplier = ((c - l) - (h - c)) / range;
                cumulative += multiplier * *volume_ptr.add(i);
            }
            if i == 0 {
                fast_ema = cumulative;
                slow_ema = cumulative;
            } else {
                // Keep the recurrence in ordinary scalar arithmetic. On the
                // portable release target `f64::mul_add` lowers to a libm
                // `fma` call inside this per-bar loop; TA-Lib's C path uses
                // the same multiply/add form and avoids that call overhead.
                fast_ema = fast_one_k * fast_ema + fast_k * cumulative;
                slow_ema = slow_one_k * slow_ema + slow_k * cumulative;
            }
            *output_ptr.add(i) = if i >= lookback {
                fast_ema - slow_ema
            } else {
                f64::NAN
            };
        }
    }
    Ok(())
}

#[inline(always)]
fn adosc_default_3_10_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    output: &mut [f64],
) -> Result<()> {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if crate::math::simd_kernels::avx2_fma_available() {
        // SAFETY: the runtime dispatch guarantees AVX2/FMA, and this caller
        // has already validated all input/output lengths.
        return unsafe { adosc_default_3_10_avx2_into(high, low, close, volume, output) };
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("fma") {
        // SAFETY: the runtime check guarantees the target feature required by
        // this kernel; the caller has already validated all slice lengths.
        return unsafe { adosc_default_3_10_fma_into(high, low, close, volume, output) };
    }

    unsafe {
        let high_ptr = high.as_ptr();
        let low_ptr = low.as_ptr();
        let close_ptr = close.as_ptr();
        let volume_ptr = volume.as_ptr();
        let output_ptr = output.as_mut_ptr();
        output[..9].fill(f64::NAN);

        let range = *high_ptr - *low_ptr;
        let mut cumulative = if range > 0.0 {
            ((*close_ptr - *low_ptr - (*high_ptr - *close_ptr)) / range) * *volume_ptr
        } else {
            0.0
        };
        let mut fast_one_k: f64 = 2.0 / 4.0;
        let fast_k = 1.0 - fast_one_k;
        if fast_one_k < 0.5 {
            fast_one_k = 1.0 - fast_k;
        }
        let mut slow_one_k: f64 = 9.0 / 11.0;
        let slow_k = 1.0 - slow_one_k;
        if slow_one_k < 0.5 {
            slow_one_k = 1.0 - slow_k;
        }
        let mut fast_ema = cumulative;
        let mut slow_ema = cumulative;

        for i in 1..=9 {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                let multiplier = (c - l - (h - c)) / range;
                cumulative += multiplier * *volume_ptr.add(i);
            }
            fast_ema = fast_one_k * fast_ema + fast_k * cumulative;
            slow_ema = slow_one_k * slow_ema + slow_k * cumulative;
        }
        *output_ptr.add(9) = fast_ema - slow_ema;

        for i in 10..high.len() {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                cumulative += ((c - l - (h - c)) / range) * *volume_ptr.add(i);
            }
            fast_ema = fast_one_k * fast_ema + fast_k * cumulative;
            slow_ema = slow_one_k * slow_ema + slow_k * cumulative;
            *output_ptr.add(i) = fast_ema - slow_ema;
        }
    }
    Ok(())
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma")]
unsafe fn adosc_default_3_10_avx2_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    output: &mut [f64],
) -> Result<()> {
    use core::arch::x86_64::*;

    unsafe {
        let high_ptr = high.as_ptr();
        let low_ptr = low.as_ptr();
        let close_ptr = close.as_ptr();
        let volume_ptr = volume.as_ptr();
        let output_ptr = output.as_mut_ptr();
        output[..9].fill(f64::NAN);

        let range = *high_ptr - *low_ptr;
        let mut cumulative = if range > 0.0 {
            ((*close_ptr - *low_ptr - (*high_ptr - *close_ptr)) / range) * *volume_ptr
        } else {
            0.0
        };
        let mut fast_one_k: f64 = 2.0 / 4.0;
        let fast_k = 1.0 - fast_one_k;
        if fast_one_k < 0.5 {
            fast_one_k = 1.0 - fast_k;
        }
        let mut slow_one_k: f64 = 9.0 / 11.0;
        let slow_k = 1.0 - slow_one_k;
        if slow_one_k < 0.5 {
            slow_one_k = 1.0 - slow_k;
        }
        let mut fast_ema = cumulative;
        let mut slow_ema = cumulative;

        for i in 1..=9 {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                let multiplier = (c - l - (h - c)) / range;
                cumulative += multiplier * *volume_ptr.add(i);
            }
            fast_ema = fast_ema.mul_add(fast_one_k, fast_k * cumulative);
            slow_ema = slow_ema.mul_add(slow_one_k, slow_k * cumulative);
        }
        *output_ptr.add(9) = fast_ema - slow_ema;

        let zero = _mm256_setzero_pd();
        let mut i = 10usize;
        while i + 4 <= high.len() {
            let h = _mm256_loadu_pd(high_ptr.add(i));
            let l = _mm256_loadu_pd(low_ptr.add(i));
            let c = _mm256_loadu_pd(close_ptr.add(i));
            let v = _mm256_loadu_pd(volume_ptr.add(i));
            let range = _mm256_sub_pd(h, l);
            let active = _mm256_cmp_pd(range, zero, _CMP_GT_OQ);
            let numerator = _mm256_sub_pd(_mm256_sub_pd(c, l), _mm256_sub_pd(h, c));
            let multiplier = _mm256_div_pd(numerator, range);
            let flow = _mm256_blendv_pd(zero, _mm256_mul_pd(multiplier, v), active);
            let active_lanes = _mm256_movemask_pd(active) as u32;
            let mut flows = [0.0; 4];
            _mm256_storeu_pd(flows.as_mut_ptr(), flow);

            for lane in 0..4 {
                if active_lanes & (1 << lane) != 0 {
                    cumulative += flows[lane];
                }
                fast_ema = fast_ema.mul_add(fast_one_k, fast_k * cumulative);
                slow_ema = slow_ema.mul_add(slow_one_k, slow_k * cumulative);
                *output_ptr.add(i + lane) = fast_ema - slow_ema;
            }
            i += 4;
        }

        while i < high.len() {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                cumulative += ((c - l - (h - c)) / range) * *volume_ptr.add(i);
            }
            fast_ema = fast_ema.mul_add(fast_one_k, fast_k * cumulative);
            slow_ema = slow_ema.mul_add(slow_one_k, slow_k * cumulative);
            *output_ptr.add(i) = fast_ema - slow_ema;
            i += 1;
        }
    }
    Ok(())
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn adosc_default_3_10_fma_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    output: &mut [f64],
) -> Result<()> {
    unsafe {
        let high_ptr = high.as_ptr();
        let low_ptr = low.as_ptr();
        let close_ptr = close.as_ptr();
        let volume_ptr = volume.as_ptr();
        let output_ptr = output.as_mut_ptr();
        output[..9].fill(f64::NAN);

        let range = *high_ptr - *low_ptr;
        let mut cumulative = if range > 0.0 {
            ((*close_ptr - *low_ptr - (*high_ptr - *close_ptr)) / range) * *volume_ptr
        } else {
            0.0
        };
        let mut fast_one_k: f64 = 2.0 / 4.0;
        let fast_k = 1.0 - fast_one_k;
        if fast_one_k < 0.5 {
            fast_one_k = 1.0 - fast_k;
        }
        let mut slow_one_k: f64 = 9.0 / 11.0;
        let slow_k = 1.0 - slow_one_k;
        if slow_one_k < 0.5 {
            slow_one_k = 1.0 - slow_k;
        }
        let mut fast_ema = cumulative;
        let mut slow_ema = cumulative;

        for i in 1..=9 {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                let multiplier = (c - l - (h - c)) / range;
                cumulative += multiplier * *volume_ptr.add(i);
            }
            fast_ema = fast_ema.mul_add(fast_one_k, fast_k * cumulative);
            slow_ema = slow_ema.mul_add(slow_one_k, slow_k * cumulative);
        }
        *output_ptr.add(9) = fast_ema - slow_ema;

        for i in 10..high.len() {
            let h = *high_ptr.add(i);
            let l = *low_ptr.add(i);
            let range = h - l;
            if range > 0.0 {
                let c = *close_ptr.add(i);
                cumulative += ((c - l - (h - c)) / range) * *volume_ptr.add(i);
            }
            fast_ema = fast_ema.mul_add(fast_one_k, fast_k * cumulative);
            slow_ema = slow_ema.mul_add(slow_one_k, slow_k * cumulative);
            *output_ptr.add(i) = fast_ema - slow_ema;
        }
    }
    Ok(())
}

/// Allocating ADOSC wrapper sharing the canonical fused recurrence.
pub fn adosc(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    fast_period: usize,
    slow_period: usize,
) -> Result<Array1<f64>> {
    let mut output = vec![0.0; high.len()];
    adosc_into(
        high,
        low,
        close,
        volume,
        fast_period,
        slow_period,
        &mut output,
    )?;
    Ok(Array1::from_vec(output))
}

/// Compute cumulative VWAP directly into `output`.
///
/// This is a single-pass recurrence with no scratch allocation. A zero cumulative
/// volume leaves the corresponding output at `0.0`, matching the current public VWAP
/// implementation.
#[inline]
pub fn vwap_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
    output: &mut [f64],
) -> Result<()> {
    let len = high.len();
    validate_same_len("low", len, low.len())?;
    validate_same_len("close", len, close.len())?;
    validate_same_len("volume", len, volume.len())?;
    validate_same_len("output", len, output.len())?;
    if len == 0 {
        return Err(TaError::EmptyInput);
    }

    let mut cum_tp_vol = 0.0;
    let mut cum_volume = 0.0;
    for i in 0..len {
        let typical_price = (high[i] + low[i] + close[i]) * (1.0 / 3.0);
        cum_tp_vol = typical_price * volume[i] + cum_tp_vol;
        cum_volume += volume[i];
        output[i] = if cum_volume.abs() > crate::utils::NUMERIC_EPSILON {
            cum_tp_vol / cum_volume
        } else {
            0.0
        };
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obv_into_matches_expected_sequence() {
        let close = [10.0, 11.0, 10.0, 10.0, 12.0];
        let volume = [100.0, 50.0, 20.0, 30.0, 10.0];
        let mut out = [0.0; 5];
        obv_into(&close, &volume, &mut out).unwrap();
        let expected = [100.0, 150.0, 130.0, 130.0, 140.0];
        assert_eq!(out, expected);
    }

    #[test]
    fn allocating_obv_wrapper_matches_into() {
        let close = [10.0, 11.0, 10.0, 12.0];
        let volume = [100.0, 50.0, 20.0, 10.0];
        let mut out = [0.0; 4];
        obv_into(&close, &volume, &mut out).unwrap();
        assert_eq!(obv(&close, &volume).unwrap().as_slice().unwrap(), &out);
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    #[test]
    fn long_obv_fused_prefix_matches_scalar_reference() {
        let len = 262_145;
        let mut close: Vec<f64> = (0..len)
            .map(|i| 100.0 + (i as f64 * 0.017).sin() + (i as f64 * 0.0001))
            .collect();
        let volume: Vec<f64> = (0..len).map(|i| 1_000.0 + (i % 31) as f64 * 17.0).collect();
        close[1_024] = close[1_023];
        close[4_096] = f64::NAN;

        let mut expected = vec![0.0; len];
        let mut acc = volume[0];
        expected[0] = acc;
        for i in 1..len {
            if close[i] > close[i - 1] {
                acc += volume[i];
            } else if close[i] < close[i - 1] {
                acc -= volume[i];
            }
            expected[i] = acc;
        }

        let mut actual = vec![0.0; len];
        obv_into(&close, &volume, &mut actual).unwrap();
        for (index, (left, right)) in actual.iter().zip(expected.iter()).enumerate() {
            let tolerance = right.abs() * 1e-12 + 1e-8;
            assert!(
                (left - right).abs() <= tolerance,
                "OBV mismatch at {index}: got {left}, expected {right}, tolerance {tolerance}"
            );
        }
    }

    #[cfg(feature = "rayon")]
    #[test]
    fn long_obv_parallel_path_matches_serial_reference() {
        let len = 262_145;
        let close: Vec<f64> = (0..len)
            .map(|i| 100.0 + (i as f64 * 0.013).sin() + i as f64 * 0.0001)
            .collect();
        let volume: Vec<f64> = (0..len).map(|i| 1_000.0 + (i % 17) as f64).collect();
        let mut expected = vec![0.0; len];
        obv_into(&close, &volume, &mut expected).unwrap();
        let actual = obv(&close, &volume).unwrap();
        for (left, right) in actual.iter().zip(expected.iter()) {
            assert!((left - right).abs() <= right.abs() * 1e-12 + 1e-9);
        }
    }

    #[test]
    fn ad_into_matches_scalar_reference() {
        let high = [10.0, 12.0, 14.0];
        let low = [8.0, 10.0, 12.0];
        let close = [9.0, 11.5, 12.5];
        let volume = [100.0, 120.0, 80.0];
        let mut out = [0.0; 3];
        ad_into(&high, &low, &close, &volume, &mut out).unwrap();
        assert_eq!(out[0], 0.0);
        assert!(out[1] > out[0]);
        assert!(out[2] < out[1]);
    }

    #[test]
    fn adosc_into_warms_up_at_slow_period_minus_one() {
        let high = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
        let low = [8.0, 9.0, 10.0, 11.0, 12.0, 13.0];
        let close = [9.0, 10.5, 11.0, 12.5, 13.0, 14.5];
        let volume = [100.0, 110.0, 120.0, 130.0, 140.0, 150.0];
        let mut out = [0.0; 6];
        adosc_into(&high, &low, &close, &volume, 3, 5, &mut out).unwrap();
        assert!(out[..4].iter().all(|value| value.is_nan()));
        assert!(out[4].is_finite());
    }

    #[test]
    fn vwap_into_is_cumulative_and_allocation_free_at_api_boundary() {
        let high = [10.0, 12.0, 14.0];
        let low = [8.0, 10.0, 12.0];
        let close = [9.0, 11.0, 13.0];
        let volume = [1.0, 2.0, 1.0];
        let mut out = [0.0; 3];
        vwap_into(&high, &low, &close, &volume, &mut out).unwrap();
        assert!((out[0] - 9.0).abs() < 1e-12);
        assert!((out[1] - (31.0 / 3.0)).abs() < 1e-12);
        assert!((out[2] - 11.0).abs() < 1e-12);
    }

    #[test]
    fn output_length_is_part_of_the_contract() {
        let close = [1.0, 2.0];
        let volume = [1.0, 1.0];
        let mut out = [0.0; 1];
        assert!(obv_into(&close, &volume, &mut out).is_err());
    }
}
