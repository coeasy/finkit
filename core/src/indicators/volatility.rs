use crate::error::{Result, TaError};
use crate::utils::validate_input;
use ndarray::Array1;

#[inline]
fn validate_ohlc(high: &[f64], low: &[f64], close: &[f64]) -> Result<()> {
    if high.len() != low.len() || high.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    Ok(())
}

#[inline]
fn validate_output(input_len: usize, output_len: usize) -> Result<()> {
    if input_len != output_len {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    Ok(())
}

#[inline]
fn true_range_at(high: &[f64], low: &[f64], close: &[f64], index: usize) -> f64 {
    // All callers validate equal lengths and invoke this only for an index in
    // `1..len`, so these three hot-path loads are in bounds.
    let (h, l, previous_close) = unsafe {
        (
            *high.get_unchecked(index),
            *low.get_unchecked(index),
            *close.get_unchecked(index - 1),
        )
    };
    (h - l)
        .max((h - previous_close).abs())
        .max((l - previous_close).abs())
}

/// Average True Range (ATR), TA-Lib-compatible Wilder semantics.
pub fn atr(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Result<Array1<f64>> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), period + 1)?;
    let mut output = Array1::from(crate::utils::uninit_output(high.len()));
    atr_into(
        high,
        low,
        close,
        period,
        output.as_slice_mut().expect("owned Array1 is contiguous"),
    )?;
    Ok(output)
}

/// Compute ATR directly into caller-owned output.
///
/// The first valid value is at `period`; rows before it are NaN. The seed is
/// `SMA(TR[1..=period])`, matching TA-Lib's previous-close requirement.
pub fn atr_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    period: usize,
    output: &mut [f64],
) -> Result<()> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), period + 1)?;
    validate_output(high.len(), output.len())?;

    // See `math::leading_warmup`: `MA(HIGH, 5)`, `MA(LOW, 5)` and `MA(CLOSE, 5)`
    // share one upstream warm-up, so strip it from all three (the widest run
    // wins) instead of letting the Wilder seed absorb `NaN`.
    let start = crate::math::leading_warmup(high)
        .max(crate::math::leading_warmup(low))
        .max(crate::math::leading_warmup(close));
    if start > 0 {
        output.fill(f64::NAN);
        if start + period + 1 <= high.len() {
            atr_into(
                &high[start..],
                low.get(start..).unwrap_or(&[]),
                close.get(start..).unwrap_or(&[]),
                period,
                &mut output[start..],
            )?;
        }
        return Ok(());
    }

    output[..period].fill(f64::NAN);

    let mut tr_sum = 0.0;
    for index in 1..=period {
        tr_sum += true_range_at(high, low, close, index);
    }
    let mut previous_atr = tr_sum / period as f64;
    output[period] = previous_atr;

    let inverse_period = 1.0 / period as f64;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("fma") {
        let decay = 1.0 - inverse_period;
        if std::is_x86_feature_detected!("avx2") {
            let _ = unsafe {
                atr_steady_avx2::<false>(
                    high,
                    low,
                    close,
                    output,
                    period + 1,
                    previous_atr,
                    inverse_period,
                    decay,
                )
            };
        } else {
            unsafe {
                atr_steady_fma(
                    high,
                    low,
                    close,
                    output,
                    period + 1,
                    previous_atr,
                    inverse_period,
                    decay,
                )
            };
        }
        return Ok(());
    }

    let output_ptr = output.as_mut_ptr();
    let mut index = period + 1;
    while index < high.len() {
        let true_range = true_range_at(high, low, close, index);
        previous_atr += (true_range - previous_atr) * inverse_period;
        unsafe {
            *output_ptr.add(index) = previous_atr;
        }
        index += 1;
    }
    Ok(())
}

/// Compute formula-profile ATR while checking the all-finite contract during
/// the seed and recurrence passes. The generic formula executor returns an
/// all-NaN result when any OHLC input is non-finite. Scanning all three input
/// columns before calling `atr_into` duplicated the kernel's input traffic, so
/// this path detects exceptional values as each row is already loaded and
/// replaces the output only on the exceptional path.
pub(crate) fn atr_formula_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    period: usize,
    output: &mut [f64],
) -> Result<()> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), period + 1)?;
    validate_output(high.len(), output.len())?;

    output[..period].fill(f64::NAN);
    let mut tr_seed = 0.0;
    for index in 0..=period {
        if !high[index].is_finite() || !low[index].is_finite() || !close[index].is_finite() {
            output.fill(f64::NAN);
            return Ok(());
        }
        if index > 0 {
            tr_seed += true_range_at(high, low, close, index);
        }
    }

    let mut previous_atr = tr_seed / period as f64;
    output[period] = previous_atr;
    let inverse_period = 1.0 / period as f64;
    let decay = 1.0 - inverse_period;

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("fma") && std::is_x86_feature_detected!("avx2") {
        let valid = unsafe {
            atr_steady_avx2::<true>(
                high,
                low,
                close,
                output,
                period + 1,
                previous_atr,
                inverse_period,
                decay,
            )
        };
        if !valid {
            output.fill(f64::NAN);
        }
        return Ok(());
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    let use_fma = std::is_x86_feature_detected!("fma");
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    let use_fma = false;
    for index in period + 1..high.len() {
        if !high[index].is_finite() || !low[index].is_finite() || !close[index].is_finite() {
            output.fill(f64::NAN);
            return Ok(());
        }
        let true_range = true_range_at(high, low, close, index);
        previous_atr = if use_fma {
            previous_atr.mul_add(decay, true_range * inverse_period)
        } else {
            previous_atr + (true_range - previous_atr) * inverse_period
        };
        output[index] = previous_atr;
    }
    Ok(())
}

/// Compute four independent true ranges in parallel while retaining the
/// original serial Wilder recurrence and its FMA rounding for each output.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma")]
unsafe fn atr_steady_avx2<const CHECK_FINITE_INPUTS: bool>(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    output: &mut [f64],
    start: usize,
    mut previous_atr: f64,
    inverse_period: f64,
    decay: f64,
) -> bool {
    use core::arch::x86_64::*;

    let abs_mask = _mm256_castsi256_pd(_mm256_set1_epi64x(i64::MIN));
    let zero = _mm256_setzero_pd();
    let high_ptr = high.as_ptr();
    let low_ptr = low.as_ptr();
    let close_ptr = close.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let mut ranges = [0.0_f64; 4];
    let mut index = start;

    while index + 4 <= high.len() {
        let (ranges_vec, exceptional_mask) = unsafe {
            let highs = _mm256_loadu_pd(high_ptr.add(index));
            let lows = _mm256_loadu_pd(low_ptr.add(index));
            let previous_closes = _mm256_loadu_pd(close_ptr.add(index - 1));
            if CHECK_FINITE_INPUTS {
                let infinity = _mm256_set1_pd(f64::INFINITY);
                let nonfinite = _mm256_or_pd(
                    _mm256_cmp_pd(_mm256_andnot_pd(abs_mask, highs), infinity, _CMP_NLT_UQ),
                    _mm256_or_pd(
                        _mm256_cmp_pd(_mm256_andnot_pd(abs_mask, lows), infinity, _CMP_NLT_UQ),
                        _mm256_cmp_pd(
                            _mm256_andnot_pd(abs_mask, _mm256_loadu_pd(close_ptr.add(index))),
                            infinity,
                            _CMP_NLT_UQ,
                        ),
                    ),
                );
                if _mm256_movemask_pd(nonfinite) != 0 {
                    return false;
                }
            }
            let high_low = _mm256_sub_pd(highs, lows);
            let high_previous = _mm256_andnot_pd(abs_mask, _mm256_sub_pd(highs, previous_closes));
            let low_previous = _mm256_andnot_pd(abs_mask, _mm256_sub_pd(lows, previous_closes));
            let invalid = _mm256_or_pd(
                _mm256_cmp_pd(high_low, high_low, _CMP_UNORD_Q),
                _mm256_or_pd(
                    _mm256_cmp_pd(high_previous, high_previous, _CMP_UNORD_Q),
                    _mm256_cmp_pd(low_previous, low_previous, _CMP_UNORD_Q),
                ),
            );
            let true_ranges = _mm256_max_pd(_mm256_max_pd(high_low, high_previous), low_previous);
            // Preserve scalar f64::max signed-zero behavior on degenerate
            // zero-range bars; ordinary positive ranges stay on the SIMD path.
            let zero_range = _mm256_cmp_pd(true_ranges, zero, _CMP_EQ_OQ);
            (
                true_ranges,
                _mm256_movemask_pd(_mm256_or_pd(invalid, zero_range)),
            )
        };
        unsafe { _mm256_storeu_pd(ranges.as_mut_ptr(), ranges_vec) };

        for lane in 0..4 {
            let true_range = if exceptional_mask & (1 << lane) != 0 {
                true_range_at(high, low, close, index + lane)
            } else {
                ranges[lane]
            };
            previous_atr = previous_atr.mul_add(decay, true_range * inverse_period);
            unsafe { *output_ptr.add(index + lane) = previous_atr };
        }
        index += 4;
    }

    while index < high.len() {
        if CHECK_FINITE_INPUTS
            && (!high[index].is_finite() || !low[index].is_finite() || !close[index].is_finite())
        {
            return false;
        }
        let true_range = true_range_at(high, low, close, index);
        previous_atr = previous_atr.mul_add(decay, true_range * inverse_period);
        unsafe { *output_ptr.add(index) = previous_atr };
        index += 1;
    }
    true
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "fma")]
unsafe fn atr_steady_fma(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    output: &mut [f64],
    start: usize,
    mut previous_atr: f64,
    inverse_period: f64,
    decay: f64,
) {
    for index in start..high.len() {
        let true_range = true_range_at(high, low, close, index);
        // Compute the independent input scaling before the dependent update;
        // the equivalent recurrence shortens the previous-ATR dependency path.
        previous_atr = previous_atr.mul_add(decay, true_range * inverse_period);
        output[index] = previous_atr;
    }
}

/// Normalized Average True Range (NATR), expressed as a percentage of close.
pub fn natr(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Result<Array1<f64>> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), period + 1)?;
    let mut output = Array1::from(crate::utils::uninit_output(high.len()));
    natr_into(
        high,
        low,
        close,
        period,
        output.as_slice_mut().expect("owned Array1 is contiguous"),
    )?;
    Ok(output)
}

/// Compute NATR directly into caller-owned output without allocating an ATR array.
pub fn natr_into(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    period: usize,
    output: &mut [f64],
) -> Result<()> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), period + 1)?;
    validate_output(high.len(), output.len())?;

    // See `math::leading_warmup`: `MA(HIGH, 5)`, `MA(LOW, 5)` and `MA(CLOSE, 5)`
    // share one upstream warm-up, so strip it from all three (the widest run
    // wins) instead of letting the Wilder seed absorb `NaN`.
    let start = crate::math::leading_warmup(high)
        .max(crate::math::leading_warmup(low))
        .max(crate::math::leading_warmup(close));
    if start > 0 {
        output.fill(f64::NAN);
        if start + period + 1 <= high.len() {
            natr_into(
                &high[start..],
                low.get(start..).unwrap_or(&[]),
                close.get(start..).unwrap_or(&[]),
                period,
                &mut output[start..],
            )?;
        }
        return Ok(());
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
        // NATR has the same serial Wilder recurrence as ATR, followed by an
        // independent normalization. Normalize four completed recurrence
        // values with one packed divide instead of four scalar divides.
        unsafe { natr_into_avx2(high, low, close, period, output) };
        return Ok(());
    }

    output[..period].fill(f64::NAN);

    let mut tr_sum = 0.0;
    for index in 1..=period {
        tr_sum += true_range_at(high, low, close, index);
    }
    let mut previous_atr = tr_sum / period as f64;

    let seed_close = close[period];
    output[period] = if !crate::utils::is_exact_zero(seed_close) {
        previous_atr / seed_close * 100.0
    } else {
        0.0
    };

    let inverse_period = 1.0 / period as f64;
    let output_ptr = output.as_mut_ptr();
    let close_ptr = close.as_ptr();
    let mut index = period + 1;
    while index < high.len() {
        let true_range = true_range_at(high, low, close, index);
        previous_atr += (true_range - previous_atr) * inverse_period;
        let current_close = unsafe { *close_ptr.add(index) };
        let current_natr = if !crate::utils::is_exact_zero(current_close) {
            previous_atr / current_close * 100.0
        } else {
            0.0
        };
        unsafe {
            *output_ptr.add(index) = current_natr;
        }
        index += 1;
    }
    Ok(())
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2,fma")]
unsafe fn natr_into_avx2(
    high: &[f64],
    low: &[f64],
    close: &[f64],
    period: usize,
    output: &mut [f64],
) {
    use core::arch::x86_64::*;

    output[..period].fill(f64::NAN);
    let mut tr_sum = 0.0;
    for index in 1..=period {
        tr_sum += true_range_at(high, low, close, index);
    }
    let mut previous_atr = tr_sum / period as f64;
    let seed_close = close[period];
    output[period] = if !crate::utils::is_exact_zero(seed_close) {
        previous_atr / seed_close * 100.0
    } else {
        0.0
    };

    let inverse_period = 1.0 / period as f64;
    let decay = 1.0 - inverse_period;
    let abs_mask = _mm256_castsi256_pd(_mm256_set1_epi64x(i64::MIN));
    let zero = _mm256_setzero_pd();
    let hundred = _mm256_set1_pd(100.0);
    let high_ptr = high.as_ptr();
    let low_ptr = low.as_ptr();
    let close_ptr = close.as_ptr();
    let output_ptr = output.as_mut_ptr();
    let mut ranges = [0.0_f64; 4];
    let mut values = [0.0_f64; 4];
    let mut index = period + 1;

    while index + 4 <= high.len() {
        let (ranges_vec, invalid_mask) = unsafe {
            let highs = _mm256_loadu_pd(high_ptr.add(index));
            let lows = _mm256_loadu_pd(low_ptr.add(index));
            let previous_closes = _mm256_loadu_pd(close_ptr.add(index - 1));
            let high_low = _mm256_sub_pd(highs, lows);
            let high_previous = _mm256_andnot_pd(abs_mask, _mm256_sub_pd(highs, previous_closes));
            let low_previous = _mm256_andnot_pd(abs_mask, _mm256_sub_pd(lows, previous_closes));
            let invalid = _mm256_or_pd(
                _mm256_cmp_pd(high_low, high_low, _CMP_UNORD_Q),
                _mm256_or_pd(
                    _mm256_cmp_pd(high_previous, high_previous, _CMP_UNORD_Q),
                    _mm256_cmp_pd(low_previous, low_previous, _CMP_UNORD_Q),
                ),
            );
            let ranges = _mm256_max_pd(_mm256_max_pd(high_low, high_previous), low_previous);
            (ranges, _mm256_movemask_pd(invalid))
        };
        unsafe { _mm256_storeu_pd(ranges.as_mut_ptr(), ranges_vec) };

        for lane in 0..4 {
            let true_range = if invalid_mask & (1 << lane) != 0 {
                true_range_at(high, low, close, index + lane)
            } else {
                ranges[lane]
            };
            previous_atr = decay.mul_add(previous_atr, inverse_period * true_range);
            values[lane] = previous_atr;
        }

        let normalized = unsafe {
            let atrs = _mm256_loadu_pd(values.as_ptr());
            let closes = _mm256_loadu_pd(close_ptr.add(index));
            let is_zero = _mm256_cmp_pd(closes, zero, _CMP_EQ_OQ);
            let scaled = _mm256_mul_pd(_mm256_div_pd(atrs, closes), hundred);
            _mm256_blendv_pd(scaled, zero, is_zero)
        };
        unsafe { _mm256_storeu_pd(output_ptr.add(index), normalized) };
        index += 4;
    }

    while index < high.len() {
        let true_range = true_range_at(high, low, close, index);
        previous_atr = decay.mul_add(previous_atr, inverse_period * true_range);
        let current_close = unsafe { *close_ptr.add(index) };
        let current_natr = if !crate::utils::is_exact_zero(current_close) {
            previous_atr / current_close * 100.0
        } else {
            0.0
        };
        unsafe { output_ptr.add(index).write(current_natr) };
        index += 1;
    }
}

/// True Range (TRANGE) with TA-Lib-compatible first-row warm-up.
pub fn trange(high: &[f64], low: &[f64], close: &[f64]) -> Result<Array1<f64>> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), 1)?;
    let mut output = Array1::<f64>::zeros(high.len());
    trange_into(
        high,
        low,
        close,
        output.as_slice_mut().expect("owned Array1 is contiguous"),
    )?;
    Ok(output)
}

/// Compute True Range directly into caller-owned output.
///
/// TA-Lib has no previous close for row zero, so `output[0]` is NaN. Remaining
/// values are written by the SIMD true-range primitive in one pass.
pub fn trange_into(high: &[f64], low: &[f64], close: &[f64], output: &mut [f64]) -> Result<()> {
    validate_ohlc(high, low, close)?;
    validate_input(high.len(), 1)?;
    validate_output(high.len(), output.len())?;

    output[0] = f64::NAN;
    if high.len() > 1 {
        crate::math::simd_ops::simd_true_range(
            &high[1..],
            &low[1..],
            &close[..close.len() - 1],
            &mut output[1..],
        );
    }
    Ok(())
}

/// Compute the DZH `TR()` true range directly into caller-owned output.
///
/// Bar 0 is `high - low`. That single bar is the entire difference from
/// [`trange_into`], which follows the TA-Lib convention of `NaN` at row zero
/// because TA-Lib has no previous close there; DZH substitutes the bar's own
/// range instead. Both are legitimately "true range" for their own contract, so
/// the two live side by side rather than one being folded into the other.
///
/// The **output length is the contract**: every slot is written. The inputs must
/// each be at least that long — a longer series has its tail ignored, which is
/// what the tree path's `fn_tr` has always done by iterating to `ctx.data_len`.
pub fn trange_dzh_into(high: &[f64], low: &[f64], close: &[f64], output: &mut [f64]) -> Result<()> {
    let len = output.len();
    if len == 0 || high.len() < len || low.len() < len || close.len() < len {
        return Err(TaError::InvalidParameter {
            name: "high, low, close".to_string(),
            constraint: "must each span the output length".to_string(),
        });
    }

    output[0] = high[0] - low[0];
    for index in 1..len {
        let high_low = high[index] - low[index];
        let high_close = (high[index] - close[index - 1]).abs();
        let low_close = (low[index] - close[index - 1]).abs();
        output[index] = high_low.max(high_close).max(low_close);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    fn assert_array_matches_slice(a: &Array1<f64>, b: &[f64]) {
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
    fn trange_has_talib_warmup_and_into_matches() {
        let high = vec![10.0, 12.0, 14.0];
        let low = vec![8.0, 10.0, 12.0];
        let close = vec![9.0, 11.0, 13.0];
        let result = trange(&high, &low, &close).unwrap();
        assert!(result[0].is_nan());
        assert_relative_eq!(result[1], 3.0, epsilon = 1e-10);

        let mut output = vec![0.0; high.len()];
        trange_into(&high, &low, &close, &mut output).unwrap();
        assert_array_matches_slice(&result, &output);
    }

    #[test]
    fn atr_into_matches_allocating_api() {
        let high = vec![10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0];
        let low = vec![8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0];
        let close = vec![9.0, 11.0, 13.0, 15.0, 17.0, 19.0, 21.0];
        let expected = atr(&high, &low, &close, 5).unwrap();
        let mut output = vec![0.0; high.len()];
        atr_into(&high, &low, &close, 5, &mut output).unwrap();
        assert_array_matches_slice(&expected, &output);
        assert!(output[..5].iter().all(|value| value.is_nan()));
        assert!(output[5].is_finite());
    }

    #[test]
    fn atr_zero_range_block_preserves_positive_zero() {
        let high = vec![100.0; 22];
        let low = vec![100.0; 22];
        let close = vec![100.0; 22];
        let mut output = vec![f64::NAN; high.len()];

        atr_into(&high, &low, &close, 14, &mut output).unwrap();

        assert!(output[..14].iter().all(|value| value.is_nan()));
        assert!(output[14..].iter().all(|value| *value == 0.0));
        assert!(output[14..].iter().all(|value| !value.is_sign_negative()));
    }

    #[test]
    fn atr_fma_path_matches_scalar_reference_with_nan_and_tail() {
        let len = 101;
        let mut high: Vec<f64> = (0..len)
            .map(|index| 100.0 + index as f64 * 0.13 + 0.7)
            .collect();
        let mut low: Vec<f64> = (0..len)
            .map(|index| 100.0 + index as f64 * 0.13 - 0.7)
            .collect();
        let mut close: Vec<f64> = (0..len).map(|index| 100.0 + index as f64 * 0.13).collect();
        high[32] = f64::NAN;
        close[56] = f64::NAN;
        low[77] = f64::NAN;

        let period = 14;
        let mut expected = vec![f64::NAN; len];
        let mut seed = 0.0;
        for index in 1..=period {
            seed += true_range_at(&high, &low, &close, index);
        }
        let mut previous = seed / period as f64;
        expected[period] = previous;
        for index in period + 1..len {
            let tr = true_range_at(&high, &low, &close, index);
            previous += (tr - previous) * (1.0 / period as f64);
            expected[index] = previous;
        }

        let actual = atr(&high, &low, &close, period).unwrap();
        for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
            if expected.is_nan() {
                assert!(actual.is_nan(), "index={index}");
            } else {
                assert!((actual - expected).abs() <= 1e-12, "index={index}");
            }
        }
    }

    #[test]
    fn natr_into_matches_allocating_api() {
        let high = vec![10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0];
        let low = vec![8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0];
        let close = vec![9.0, 11.0, 13.0, 15.0, 17.0, 19.0, 21.0];
        let expected = natr(&high, &low, &close, 5).unwrap();
        let mut output = vec![0.0; high.len()];
        natr_into(&high, &low, &close, 5, &mut output).unwrap();
        assert_array_matches_slice(&expected, &output);
        assert!(output[..5].iter().all(|value| value.is_nan()));
        assert!(output[5].is_finite());
    }
}
