use crate::error::{Result, TaError};
use crate::utils::{init_output, validate_input, validate_param};
use ndarray::Array1;

/// Heikin-Ashi candlestick result
#[derive(Debug, Clone)]
pub struct HeikinAshiResult {
    pub ha_open: Array1<f64>,
    pub ha_high: Array1<f64>,
    pub ha_low: Array1<f64>,
    pub ha_close: Array1<f64>,
}

/// Heikin-Ashi (HA) candlestick transformation
///
/// Converts standard OHLC data into Heikin-Ashi smoothed candles.
///
/// # Formulas
/// - HA_Close = (Open + High + Low + Close) / 4
/// - HA_Open\[0\] = (Open\[0\] + Close\[0\]) / 2
/// - HA_Open\[i\] = (HA_Open\[i-1\] + HA_Close\[i-1\]) / 2
/// - HA_High = max(High, HA_Open, HA_Close)
/// - HA_Low = min(Low, HA_Open, HA_Close)
#[inline]
pub fn heikin_ashi(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<HeikinAshiResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;

    let len = open.len();
    // Every candle produces all four values, including NaNs for a bad input
    // row, so skip four zero-initializing allocations and write each slot once.
    let mut ha_o = crate::utils::uninit_output(len);
    let mut ha_h = crate::utils::uninit_output(len);
    let mut ha_l = crate::utils::uninit_output(len);
    let mut ha_c = crate::utils::uninit_output(len);

    if len == 0 {
        return Ok(HeikinAshiResult {
            ha_open: Array1::from_vec(ha_o),
            ha_high: Array1::from_vec(ha_h),
            ha_low: Array1::from_vec(ha_l),
            ha_close: Array1::from_vec(ha_c),
        });
    }

    let (out_open, out_high, out_low, out_close) = (
        ha_o.as_mut_ptr(),
        ha_h.as_mut_ptr(),
        ha_l.as_mut_ptr(),
        ha_c.as_mut_ptr(),
    );

    let (o, h, l, c) = (open[0], high[0], low[0], close[0]);
    let hc = (o + h + l + c) * 0.25;
    let mut has_previous = !hc.is_nan();
    let (mut prev_open, mut prev_close) = if has_previous {
        let ho = (o + c) * 0.5;
        unsafe {
            out_open.write(ho);
            out_high.write(h.max(ho).max(hc));
            out_low.write(l.min(ho).min(hc));
            out_close.write(hc);
        }
        (ho, hc)
    } else {
        unsafe {
            out_open.write(f64::NAN);
            out_high.write(f64::NAN);
            out_low.write(f64::NAN);
            out_close.write(f64::NAN);
        }
        (0.0, 0.0)
    };

    let mut scalar_start = 1;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    // The four-lane path has a small fixed validation/stack cost per chunk;
    // benchmark its crossover at the release-gate's 1K short-input size.
    if len >= 1_000 && has_previous && std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 is detected above. The helper processes only complete
        // four-row chunks and returns the first row it did not initialize.
        (scalar_start, prev_open, prev_close) = unsafe {
            heikin_ashi_avx2(
                open, high, low, close, out_open, out_high, out_low, out_close, prev_open,
                prev_close,
            )
        };
    }
    let (open_ptr, high_ptr, low_ptr, close_ptr) =
        (open.as_ptr(), high.as_ptr(), low.as_ptr(), close.as_ptr());
    // With a valid first bar, the recurrence needs no `has_previous` branch
    // unless an exceptional row breaks the chain. Keep that uncommon recovery
    // in the general loop and let ordinary price series use a straight loop.
    if has_previous {
        let mut index = scalar_start;
        while index < len {
            // SAFETY: the input slices have equal lengths and index is in
            // 1..len.
            let (o, h, l, c) = unsafe {
                (
                    *open_ptr.add(index),
                    *high_ptr.add(index),
                    *low_ptr.add(index),
                    *close_ptr.add(index),
                )
            };
            let hc = (o + h + l + c) * 0.25;
            if hc.is_nan() {
                unsafe {
                    out_open.add(index).write(f64::NAN);
                    out_high.add(index).write(f64::NAN);
                    out_low.add(index).write(f64::NAN);
                    out_close.add(index).write(f64::NAN);
                }
                has_previous = false;
                index += 1;
                break;
            }
            let ho = (prev_open + prev_close) * 0.5;
            unsafe {
                out_close.add(index).write(hc);
                out_open.add(index).write(ho);
                out_high.add(index).write(h.max(ho).max(hc));
                out_low.add(index).write(l.min(ho).min(hc));
            }
            prev_open = ho;
            prev_close = hc;
            index += 1;
        }
        scalar_start = index;
    }
    for index in scalar_start..len {
        // SAFETY: the input slices have equal lengths and index is in 1..len.
        let (o, h, l, c) = unsafe {
            (
                *open_ptr.add(index),
                *high_ptr.add(index),
                *low_ptr.add(index),
                *close_ptr.add(index),
            )
        };
        let hc = (o + h + l + c) * 0.25;
        if hc.is_nan() {
            has_previous = false;
            unsafe {
                out_open.add(index).write(f64::NAN);
                out_high.add(index).write(f64::NAN);
                out_low.add(index).write(f64::NAN);
                out_close.add(index).write(f64::NAN);
            }
            continue;
        }
        let ho = if has_previous {
            (prev_open + prev_close) * 0.5
        } else {
            (o + c) * 0.5
        };
        unsafe {
            out_close.add(index).write(hc);
            out_open.add(index).write(ho);
            out_high.add(index).write(h.max(ho).max(hc));
            out_low.add(index).write(l.min(ho).min(hc));
        }
        prev_open = ho;
        prev_close = hc;
        has_previous = true;
    }

    Ok(HeikinAshiResult {
        ha_open: Array1::from_vec(ha_o),
        ha_high: Array1::from_vec(ha_h),
        ha_low: Array1::from_vec(ha_l),
        ha_close: Array1::from_vec(ha_c),
    })
}

#[derive(Clone, Copy)]
pub(crate) enum HeikinAshiComponent {
    Open,
    High,
    Low,
}

/// Compute one Heikin-Ashi column without allocating the other three.
/// Formula functions use this when a caller asks for only one component.
#[inline]
pub(crate) fn heikin_ashi_component(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    component: HeikinAshiComponent,
) -> Result<Array1<f64>> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;

    let len = open.len();
    let mut output = crate::utils::uninit_output(len);
    let (mut previous_open, mut previous_close) = (0.0, 0.0);
    let mut has_previous = false;
    for index in 0..len {
        let hc = (open[index] + high[index] + low[index] + close[index]) * 0.25;
        if hc.is_nan() {
            output[index] = f64::NAN;
            has_previous = false;
            continue;
        }

        let ho = if has_previous {
            (previous_open + previous_close) * 0.5
        } else {
            (open[index] + close[index]) * 0.5
        };
        output[index] = match component {
            HeikinAshiComponent::Open => ho,
            HeikinAshiComponent::High => high[index].max(ho).max(hc),
            HeikinAshiComponent::Low => low[index].min(ho).min(hc),
        };
        previous_open = ho;
        previous_close = hc;
        has_previous = true;
    }

    Ok(Array1::from_vec(output))
}

/// AVX2 chunk path for the three independent Heikin-Ashi output columns.
/// The open recurrence is still evaluated in order; vectorizing the close,
/// high, and low calculations removes most per-row scalar work without adding
/// a pre-scan or temporary allocation. A chunk containing exceptional values
/// is left untouched and handled by the scalar path above.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn heikin_ashi_avx2(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    out_open: *mut f64,
    out_high: *mut f64,
    out_low: *mut f64,
    out_close: *mut f64,
    mut previous_open: f64,
    mut previous_close: f64,
) -> (usize, f64, f64) {
    use core::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    unsafe fn strict_finite_nonzero(value: __m256d) -> bool {
        // The fast max/min path is restricted to finite nonzero values. This
        // avoids the scalar f64::max signed-zero and NaN rules changing.
        let absolute = _mm256_andnot_pd(_mm256_set1_pd(-0.0), value);
        let finite = _mm256_cmp_pd(absolute, _mm256_set1_pd(f64::INFINITY), _CMP_LT_OQ);
        let nonzero = _mm256_cmp_pd(absolute, _mm256_setzero_pd(), _CMP_GT_OQ);
        _mm256_movemask_pd(_mm256_and_pd(finite, nonzero)) == 0b1111
    }

    let len = open.len();
    let mut index = 1usize;
    while index + 4 <= len {
        // SAFETY: the slices have equal lengths and four rows remain.
        let (o, h, l, c) = unsafe {
            (
                _mm256_loadu_pd(open.as_ptr().add(index)),
                _mm256_loadu_pd(high.as_ptr().add(index)),
                _mm256_loadu_pd(low.as_ptr().add(index)),
                _mm256_loadu_pd(close.as_ptr().add(index)),
            )
        };
        if !unsafe { strict_finite_nonzero(o) }
            || !unsafe { strict_finite_nonzero(h) }
            || !unsafe { strict_finite_nonzero(l) }
            || !unsafe { strict_finite_nonzero(c) }
        {
            return (index, previous_open, previous_close);
        }

        // Preserve the scalar expression's left-to-right addition order.
        let hc = _mm256_mul_pd(
            _mm256_add_pd(_mm256_add_pd(_mm256_add_pd(o, h), l), c),
            _mm256_set1_pd(0.25),
        );
        if !unsafe { strict_finite_nonzero(hc) } {
            return (index, previous_open, previous_close);
        }

        let mut close_values = [0.0; 4];
        // SAFETY: `close_values` has four writable f64 slots.
        unsafe { _mm256_storeu_pd(close_values.as_mut_ptr(), hc) };
        let mut open_values = [0.0; 4];
        let (mut chunk_open, mut chunk_close) = (previous_open, previous_close);
        for lane in 0..4 {
            let value = (chunk_open + chunk_close) * 0.5;
            if !value.is_finite() || value == 0.0 {
                return (index, previous_open, previous_close);
            }
            open_values[lane] = value;
            chunk_open = value;
            chunk_close = close_values[lane];
        }

        // SAFETY: both stack arrays contain four initialized f64 values.
        let (high_result, low_result) = unsafe {
            let ho = _mm256_loadu_pd(open_values.as_ptr());
            let high_result = _mm256_max_pd(_mm256_max_pd(h, ho), hc);
            let low_result = _mm256_min_pd(_mm256_min_pd(l, ho), hc);
            (high_result, low_result)
        };
        // SAFETY: the chunk is within the output slices and each vector writes
        // exactly four initialized values.
        unsafe {
            _mm256_storeu_pd(out_close.add(index), hc);
            _mm256_storeu_pd(out_open.add(index), _mm256_loadu_pd(open_values.as_ptr()));
            _mm256_storeu_pd(out_high.add(index), high_result);
            _mm256_storeu_pd(out_low.add(index), low_result);
        }
        previous_open = chunk_open;
        previous_close = chunk_close;
        index += 4;
    }
    (index, previous_open, previous_close)
}

/// ZigZag indicator result
#[derive(Debug, Clone)]
pub struct ZigZagResult {
    /// ZigZag line values (NaN except at pivot points)
    pub zigzag: Array1<f64>,
    /// Pivot points as (index, price) tuples
    pub pivots: Vec<(usize, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZigZagTrend {
    Up,
    Down,
}

/// ZigZag indicator
///
/// Identifies significant price reversals based on a percentage threshold.
/// Only pivot points are populated in the output array; all other values are NaN.
///
/// # Arguments
/// * `high` - High prices
/// * `low` - Low prices
/// * `threshold` - Reversal threshold in percent (e.g. 5.0 = 5%)
pub fn zigzag(high: &[f64], low: &[f64], threshold: f64) -> Result<ZigZagResult> {
    if high.len() != low.len() {
        return Err(TaError::InvalidParameter {
            name: "high and low".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(high.len(), 1)?;
    validate_param("threshold", "greater than 0", || threshold > 0.0)?;

    let len = high.len();
    let mut zigzag = init_output(len);
    let mut pivots = Vec::new();

    #[inline(always)]
    fn is_valid(high: &[f64], low: &[f64], i: usize) -> bool {
        !high[i].is_nan() && !low[i].is_nan() && high[i].is_finite() && low[i].is_finite()
    }

    #[inline(always)]
    fn safe_pct(diff: f64, base: f64) -> f64 {
        if base.abs() < f64::EPSILON {
            0.0
        } else {
            diff / base * 100.0
        }
    }

    if len == 1 {
        if is_valid(high, low, 0) {
            let mid = (high[0] + low[0]) / 2.0;
            pivots.push((0, mid));
            zigzag[0] = mid;
        }
        return Ok(ZigZagResult { zigzag, pivots });
    }

    let first_valid = (0..len).find(|&i| is_valid(high, low, i));
    let first = match first_valid {
        Some(idx) => idx,
        None => return Ok(ZigZagResult { zigzag, pivots }),
    };

    let mut trend: Option<ZigZagTrend> = None;
    let mut ext_idx = first;
    let mut ext_val = 0.0_f64;

    for i in (first + 1)..len {
        if !is_valid(high, low, i) {
            continue;
        }

        match trend {
            None => {
                let rise_pct = safe_pct(high[i] - low[first], low[first]);
                let fall_pct = safe_pct(high[first] - low[i], high[first]);

                if rise_pct >= threshold {
                    let pivot_price = low[first];
                    pivots.push((first, pivot_price));
                    zigzag[first] = pivot_price;
                    trend = Some(ZigZagTrend::Up);
                    ext_idx = i;
                    ext_val = high[i];
                } else if fall_pct >= threshold {
                    let pivot_price = high[first];
                    pivots.push((first, pivot_price));
                    zigzag[first] = pivot_price;
                    trend = Some(ZigZagTrend::Down);
                    ext_idx = i;
                    ext_val = low[i];
                }
            }
            Some(ZigZagTrend::Up) => {
                if high[i] > ext_val {
                    ext_val = high[i];
                    ext_idx = i;
                }

                if i > ext_idx {
                    let reversal_pct = safe_pct(ext_val - low[i], ext_val);
                    if reversal_pct >= threshold {
                        pivots.push((ext_idx, ext_val));
                        zigzag[ext_idx] = ext_val;
                        trend = Some(ZigZagTrend::Down);
                        ext_idx = i;
                        ext_val = low[i];
                        continue;
                    }
                }
            }
            Some(ZigZagTrend::Down) => {
                if low[i] < ext_val {
                    ext_val = low[i];
                    ext_idx = i;
                }

                if i > ext_idx {
                    let reversal_pct = safe_pct(high[i] - ext_val, ext_val);
                    if reversal_pct >= threshold {
                        pivots.push((ext_idx, ext_val));
                        zigzag[ext_idx] = ext_val;
                        trend = Some(ZigZagTrend::Up);
                        ext_idx = i;
                        ext_val = high[i];
                        continue;
                    }
                }
            }
        }
    }

    if let Some(_current_trend) = trend {
        let last_pivot = pivots.last().map(|(idx, _)| *idx);
        if last_pivot != Some(ext_idx) {
            pivots.push((ext_idx, ext_val));
            zigzag[ext_idx] = ext_val;
        }
    } else if is_valid(high, low, first) {
        let mid = (high[first] + low[first]) / 2.0;
        pivots.push((first, mid));
        zigzag[first] = mid;
    }

    Ok(ZigZagResult { zigzag, pivots })
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_heikin_ashi_basic() {
        let open = vec![10.0, 11.0, 12.0];
        let high = vec![12.0, 13.0, 14.0];
        let low = vec![9.0, 10.0, 11.0];
        let close = vec![11.0, 12.0, 13.0];

        let result = heikin_ashi(&open, &high, &low, &close).unwrap();

        assert_eq!(result.ha_close.len(), 3);
        assert_relative_eq!(
            result.ha_close[0],
            (10.0 + 12.0 + 9.0 + 11.0) / 4.0,
            epsilon = 1e-10
        );
        assert_relative_eq!(result.ha_open[0], (10.0 + 11.0) / 2.0, epsilon = 1e-10);
        assert_relative_eq!(
            result.ha_open[1],
            (result.ha_open[0] + result.ha_close[0]) / 2.0,
            epsilon = 1e-10
        );

        for i in 0..3 {
            assert!(result.ha_high[i] >= result.ha_open[i]);
            assert!(result.ha_high[i] >= result.ha_close[i]);
            assert!(result.ha_low[i] <= result.ha_open[i]);
            assert!(result.ha_low[i] <= result.ha_close[i]);
        }
    }

    #[test]
    fn single_heikin_ashi_components_match_full_output_across_nan_gaps() {
        let open = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
        let high = [12.0, 13.0, 14.0, 15.0, 16.0, 17.0];
        let low = [9.0, 10.0, 11.0, 12.0, 13.0, 14.0];
        let close = [11.0, 12.0, f64::NAN, 14.0, 15.0, 16.0];
        let full = heikin_ashi(&open, &high, &low, &close).unwrap();
        let columns = [
            (HeikinAshiComponent::Open, full.ha_open),
            (HeikinAshiComponent::High, full.ha_high),
            (HeikinAshiComponent::Low, full.ha_low),
        ];

        for (component, expected) in columns {
            let actual = heikin_ashi_component(&open, &high, &low, &close, component).unwrap();
            for (index, (&actual, &expected)) in actual.iter().zip(expected.iter()).enumerate() {
                assert!(
                    actual == expected || (actual.is_nan() && expected.is_nan()),
                    "index={index}: actual={actual}, expected={expected}"
                );
            }
        }
    }

    #[test]
    fn test_heikin_ashi_vector_chunks_match_scalar_recurrence() {
        let len = 257;
        let open: Vec<f64> = (0..len).map(|i| 100.0 + (i as f64 * 0.031).sin()).collect();
        let high: Vec<f64> = open.iter().map(|value| value + 1.5).collect();
        let low: Vec<f64> = open.iter().map(|value| value - 1.0).collect();
        let close: Vec<f64> = open
            .iter()
            .enumerate()
            .map(|(i, value)| value + (i as f64 * 0.019).cos() * 0.25)
            .collect();

        let actual = heikin_ashi(&open, &high, &low, &close).unwrap();
        let mut expected_open = vec![0.0; len];
        let mut expected_high = vec![0.0; len];
        let mut expected_low = vec![0.0; len];
        let mut expected_close = vec![0.0; len];
        expected_close[0] = (open[0] + high[0] + low[0] + close[0]) * 0.25;
        expected_open[0] = (open[0] + close[0]) * 0.5;
        expected_high[0] = high[0].max(expected_open[0]).max(expected_close[0]);
        expected_low[0] = low[0].min(expected_open[0]).min(expected_close[0]);
        for i in 1..len {
            expected_close[i] = (open[i] + high[i] + low[i] + close[i]) * 0.25;
            expected_open[i] = (expected_open[i - 1] + expected_close[i - 1]) * 0.5;
            expected_high[i] = high[i].max(expected_open[i]).max(expected_close[i]);
            expected_low[i] = low[i].min(expected_open[i]).min(expected_close[i]);
        }

        assert_eq!(actual.ha_open.as_slice().unwrap(), expected_open);
        assert_eq!(actual.ha_high.as_slice().unwrap(), expected_high);
        assert_eq!(actual.ha_low.as_slice().unwrap(), expected_low);
        assert_eq!(actual.ha_close.as_slice().unwrap(), expected_close);
    }

    #[test]
    fn test_heikin_ashi_avx2_partial_chunk_fallback_matches_scalar() {
        let len = 1_024;
        let mut open = vec![1.0; len];
        let mut high = vec![1.0; len];
        let mut low = vec![1.0; len];
        let mut close = vec![1.0; len];
        // The first AVX2 recurrence lane writes an open value; the next lane
        // computes zero and forces the scalar tail to restart at this chunk.
        open[1] = -1.0;
        high[1] = -1.0;
        low[1] = -1.0;
        close[1] = -1.0;

        let actual = heikin_ashi(&open, &high, &low, &close).unwrap();
        let mut expected_open = vec![0.0; len];
        let mut expected_high = vec![0.0; len];
        let mut expected_low = vec![0.0; len];
        let mut expected_close = vec![0.0; len];
        expected_open[0] = (open[0] + close[0]) * 0.5;
        expected_close[0] = (open[0] + high[0] + low[0] + close[0]) * 0.25;
        expected_high[0] = high[0].max(expected_open[0]).max(expected_close[0]);
        expected_low[0] = low[0].min(expected_open[0]).min(expected_close[0]);
        for index in 1..len {
            expected_open[index] = (expected_open[index - 1] + expected_close[index - 1]) * 0.5;
            expected_close[index] = (open[index] + high[index] + low[index] + close[index]) * 0.25;
            expected_high[index] = high[index]
                .max(expected_open[index])
                .max(expected_close[index]);
            expected_low[index] = low[index]
                .min(expected_open[index])
                .min(expected_close[index]);
        }

        assert_eq!(actual.ha_open.as_slice().unwrap(), expected_open);
        assert_eq!(actual.ha_high.as_slice().unwrap(), expected_high);
        assert_eq!(actual.ha_low.as_slice().unwrap(), expected_low);
        assert_eq!(actual.ha_close.as_slice().unwrap(), expected_close);
    }

    #[test]
    fn test_heikin_ashi_medium_avx2_path_matches_scalar_recurrence() {
        let len = 65_539;
        let open: Vec<f64> = (0..len).map(|i| 100.0 + (i as f64 * 0.031).sin()).collect();
        let high: Vec<f64> = open.iter().map(|value| value + 1.5).collect();
        let low: Vec<f64> = open.iter().map(|value| value - 1.0).collect();
        let close: Vec<f64> = open
            .iter()
            .enumerate()
            .map(|(i, value)| value + (i as f64 * 0.019).cos() * 0.25)
            .collect();
        let actual = heikin_ashi(&open, &high, &low, &close).unwrap();
        let mut previous_open = (open[0] + close[0]) * 0.5;
        let mut previous_close = (open[0] + high[0] + low[0] + close[0]) * 0.25;
        for i in 1..len {
            let expected_close = (open[i] + high[i] + low[i] + close[i]) * 0.25;
            let expected_open = (previous_open + previous_close) * 0.5;
            assert_eq!(actual.ha_close[i], expected_close);
            assert_eq!(actual.ha_open[i], expected_open);
            assert_eq!(
                actual.ha_high[i],
                high[i].max(expected_open).max(expected_close)
            );
            assert_eq!(
                actual.ha_low[i],
                low[i].min(expected_open).min(expected_close)
            );
            previous_open = expected_open;
            previous_close = expected_close;
        }
    }

    #[test]
    fn test_heikin_ashi_invalid_lengths() {
        let open = vec![10.0, 11.0];
        let high = vec![12.0];
        let low = vec![9.0, 10.0];
        let close = vec![11.0, 12.0];

        assert!(heikin_ashi(&open, &high, &low, &close).is_err());
    }

    #[test]
    fn test_heikin_ashi_empty_input() {
        let open: Vec<f64> = vec![];
        let high: Vec<f64> = vec![];
        let low: Vec<f64> = vec![];
        let close: Vec<f64> = vec![];

        assert!(heikin_ashi(&open, &high, &low, &close).is_err());
    }

    #[test]
    fn test_zigzag_basic_reversals() {
        let high = vec![10.0, 12.0, 15.0, 14.0, 11.0, 13.0, 16.0];
        let low = vec![8.0, 10.0, 13.0, 12.0, 9.0, 11.0, 14.0];

        let result = zigzag(&high, &low, 5.0).unwrap();

        assert_eq!(result.pivots.len(), 4);
        assert_eq!(result.pivots[0], (0, 8.0));
        assert_eq!(result.pivots[1], (2, 15.0));
        assert_eq!(result.pivots[2], (4, 9.0));
        assert_eq!(result.pivots[3], (6, 16.0));

        assert!(result.zigzag[0].is_finite());
        assert!(result.zigzag[2].is_finite());
        assert!(result.zigzag[4].is_finite());
        assert!(result.zigzag[6].is_finite());
        assert!(result.zigzag[1].is_nan());
        assert!(result.zigzag[3].is_nan());
        assert!(result.zigzag[5].is_nan());
    }

    #[test]
    fn test_zigzag_single_bar() {
        let high = vec![105.0];
        let low = vec![100.0];

        let result = zigzag(&high, &low, 5.0).unwrap();

        assert_eq!(result.pivots.len(), 1);
        assert_eq!(result.pivots[0], (0, 102.5));
        assert_relative_eq!(result.zigzag[0], 102.5, epsilon = 1e-10);
    }

    #[test]
    fn test_zigzag_no_reversal() {
        let high = vec![10.0, 10.1, 10.2];
        let low = vec![9.9, 10.0, 10.1];

        let result = zigzag(&high, &low, 5.0).unwrap();

        assert_eq!(result.pivots.len(), 1);
        assert_relative_eq!(result.pivots[0].1, 9.95, epsilon = 1e-10);
        assert!(result.zigzag[1].is_nan());
        assert!(result.zigzag[2].is_nan());
    }

    #[test]
    fn test_zigzag_invalid_lengths() {
        let high = vec![10.0, 12.0];
        let low = vec![8.0];

        assert!(zigzag(&high, &low, 5.0).is_err());
    }

    #[test]
    fn test_zigzag_invalid_threshold() {
        let high = vec![10.0, 12.0];
        let low = vec![8.0, 10.0];

        assert!(zigzag(&high, &low, 0.0).is_err());
        assert!(zigzag(&high, &low, -1.0).is_err());
    }

    #[test]
    fn test_zigzag_empty_input() {
        let high: Vec<f64> = vec![];
        let low: Vec<f64> = vec![];

        assert!(zigzag(&high, &low, 5.0).is_err());
    }

    #[test]
    fn test_zigzag_zero_prices() {
        let high = vec![0.0, 0.0, 10.0, 12.0, 8.0];
        let low = vec![0.0, 0.0, 8.0, 10.0, 6.0];

        let result = zigzag(&high, &low, 5.0).unwrap();
        for val in result.zigzag.iter() {
            assert!(!val.is_infinite(), "zigzag should never produce inf");
        }
        for (_, price) in &result.pivots {
            assert!(price.is_finite(), "pivot price should be finite");
        }
    }

    #[test]
    fn test_zigzag_all_zero_prices() {
        let high = vec![0.0, 0.0, 0.0];
        let low = vec![0.0, 0.0, 0.0];

        let result = zigzag(&high, &low, 5.0).unwrap();
        for val in result.zigzag.iter() {
            assert!(!val.is_infinite(), "zigzag should never produce inf");
        }
    }

    #[test]
    fn test_zigzag_nan_inputs() {
        let high = vec![10.0, f64::NAN, 15.0, 14.0, 11.0, f64::NAN, 16.0];
        let low = vec![8.0, f64::NAN, 13.0, 12.0, 9.0, f64::NAN, 14.0];

        let result = zigzag(&high, &low, 5.0).unwrap();
        for val in result.zigzag.iter() {
            assert!(
                !val.is_infinite(),
                "zigzag should never produce inf with NaN inputs"
            );
        }
        for (_, price) in &result.pivots {
            assert!(
                price.is_finite(),
                "pivot price should be finite with NaN inputs"
            );
        }
    }

    #[test]
    fn test_zigzag_all_nan() {
        let high = vec![f64::NAN, f64::NAN, f64::NAN];
        let low = vec![f64::NAN, f64::NAN, f64::NAN];

        let result = zigzag(&high, &low, 5.0).unwrap();
        assert!(
            result.pivots.is_empty(),
            "all NaN input should produce no pivots"
        );
    }

    #[test]
    fn test_zigzag_leading_nan() {
        let high = vec![f64::NAN, f64::NAN, 10.0, 15.0, 14.0, 9.0, 16.0];
        let low = vec![f64::NAN, f64::NAN, 8.0, 13.0, 12.0, 7.0, 14.0];

        let result = zigzag(&high, &low, 5.0).unwrap();
        for (_, price) in &result.pivots {
            assert!(price.is_finite());
        }
        assert!(result.zigzag[0].is_nan());
        assert!(result.zigzag[1].is_nan());
    }

    #[test]
    fn test_zigzag_single_bar_zero() {
        let high = vec![0.0];
        let low = vec![0.0];

        let result = zigzag(&high, &low, 5.0).unwrap();
        assert_eq!(result.pivots.len(), 1);
        assert_relative_eq!(result.pivots[0].1, 0.0, epsilon = 1e-10);
    }

    #[test]
    fn test_zigzag_single_bar_nan() {
        let high = vec![f64::NAN];
        let low = vec![f64::NAN];

        let result = zigzag(&high, &low, 5.0).unwrap();
        assert!(result.pivots.is_empty());
    }

    #[test]
    fn test_heikin_ashi_nan_gap() {
        let open = vec![10.0, f64::NAN, 12.0, 13.0];
        let high = vec![12.0, f64::NAN, 14.0, 15.0];
        let low = vec![9.0, f64::NAN, 11.0, 12.0];
        let close = vec![11.0, f64::NAN, 13.0, 14.0];

        let result = heikin_ashi(&open, &high, &low, &close).unwrap();
        assert!(result.ha_close[0].is_finite());
        assert!(result.ha_close[1].is_nan());
        assert!(result.ha_close[2].is_finite());
        assert!(result.ha_open[2].is_finite());
    }

    #[test]
    fn test_heikin_ashi_zero_prices() {
        let open = vec![0.0, 0.0, 10.0];
        let high = vec![0.0, 0.0, 12.0];
        let low = vec![0.0, 0.0, 8.0];
        let close = vec![0.0, 0.0, 11.0];

        let result = heikin_ashi(&open, &high, &low, &close).unwrap();
        for i in 0..3 {
            assert!(result.ha_close[i].is_finite());
            assert!(result.ha_open[i].is_finite());
        }
    }
}
