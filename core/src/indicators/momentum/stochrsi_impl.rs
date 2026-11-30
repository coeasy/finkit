//! `StochRSI`: RSI fed back through the stochastic transform.

use super::prelude::*;

/// Fixed-capacity monotonic queue used by STOCHRSI's RSI extrema pass.
///
/// The common TA-Lib fast-K window is tiny, so keeping candidate indices in a
/// caller-provided stack ring avoids both `VecDeque` bookkeeping and the
/// repeated full-window rescans of the cached-index path. The queue stores at
/// most one index per bar in the active window; its ring capacity is a power of
/// two and at least `window`.
struct ExtremeIndexRing<'a> {
    indices: &'a mut [usize],
    head: usize,
    count: usize,
}

impl<'a> ExtremeIndexRing<'a> {
    #[inline]
    fn new(indices: &'a mut [usize]) -> Self {
        debug_assert!(!indices.is_empty() && indices.len().is_power_of_two());
        Self {
            indices,
            head: 0,
            count: 0,
        }
    }

    #[inline(always)]
    fn expire(&mut self, index: usize, window: usize) {
        if self.count > 0 && index >= window && self.indices[self.head] <= index - window {
            self.head = (self.head + 1) & (self.indices.len() - 1);
            self.count -= 1;
        }
    }

    #[inline(always)]
    fn push<const WANT_MAX: bool>(&mut self, values: &[f64], index: usize, value: f64) {
        let mask = self.indices.len() - 1;
        while self.count > 0 {
            let back = (self.head + self.count - 1) & mask;
            let previous = values[self.indices[back]];
            let dominated = if WANT_MAX {
                previous <= value
            } else {
                previous >= value
            };
            if dominated {
                self.count -= 1;
            } else {
                break;
            }
        }
        self.indices[(self.head + self.count) & mask] = index;
        self.count += 1;
    }

    #[inline(always)]
    fn value_or(&self, values: &[f64], empty: f64) -> f64 {
        if self.count == 0 {
            empty
        } else {
            values[self.indices[self.head]]
        }
    }
}

/// Stochastic RSI (STOCHRSI)
///
/// Applies Stochastic formula to RSI values instead of price.
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let close: Vec<f64> = (0..50).map(|i| 100.0 + (i as f64 * 0.1).sin() * 10.0).collect();
/// let result = indicators::stochrsi(&close, 14, 14, 3, 3).unwrap();
/// assert_eq!(result.k.len(), 50);
/// ```
pub fn stochrsi(
    input: &[f64],
    rsi_period: usize,
    stoch_period: usize,
    fastk_period: usize,
    fastd_period: usize,
) -> Result<StochResult> {
    // The three-kernel shape this replaces (RSI array, then a raw-%K array,
    // then two SMA arrays) cost four full-length buffers and four passes. The
    // zero-copy path below is bit-identical: it parks RSI in the %D buffer,
    // rewrites %K in place, and finishes with the fused %K/%D ring pass.
    let len = input.len();
    let mut out_k = init_output(len);
    let mut out_d = init_output(len);
    {
        let k_slice = out_k.as_slice_mut().expect("owned Array1 is contiguous");
        let d_slice = out_d.as_slice_mut().expect("owned Array1 is contiguous");
        stochrsi_into(
            input,
            rsi_period,
            stoch_period,
            fastk_period,
            fastd_period,
            k_slice,
            d_slice,
        )?;
    }
    Ok(StochResult { k: out_k, d: out_d })
}

/// TA-Lib STOCHRSI with the official parameter contract.
///
/// `fastk_period` is the stochastic lookback over RSI values and
/// `fastd_period` smooths the resulting Fast-K series with the selected MA.
/// TA-Lib exposes both outputs only after the Fast-D lookback has elapsed.
pub fn stochrsi_with_ma_type(
    input: &[f64],
    timeperiod: usize,
    fastk_period: usize,
    fastd_period: usize,
    fastd_ma_type: MaType,
) -> Result<StochResult> {
    if fastk_period == 0 || fastd_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "fastk_period, fastd_period".to_string(),
            constraint: "must be greater than 0".to_string(),
        });
    }
    // TA-Lib's default SMA case can use the fused zero-copy kernel directly.
    // Keep short inputs on the general path so its established validation and
    // insufficient-data errors remain unchanged.
    if fastd_ma_type == MaType::Sma && input.len() >= timeperiod + fastk_period + fastd_period - 1 {
        let mut fastk = crate::utils::uninit_output(input.len());
        let mut fastd = crate::utils::uninit_output(input.len());
        stochrsi_into(
            input,
            timeperiod,
            fastk_period,
            1,
            fastd_period,
            &mut fastk,
            &mut fastd,
        )?;
        let output_start = timeperiod + fastk_period + fastd_period - 2;
        fastk[..output_start].fill(f64::NAN);
        return Ok(StochResult {
            k: Array1::from(fastk),
            d: Array1::from(fastd),
        });
    }
    let rsi_values = rsi(input, timeperiod)?;
    let rsi_slice = rsi_values.as_slice().unwrap();
    let rsi_start = timeperiod;
    if rsi_start >= rsi_slice.len() {
        return Err(TaError::InsufficientData {
            length: input.len(),
            required: timeperiod + fastk_period + fastd_period - 1,
        });
    }

    let valid_rsi = &rsi_slice[rsi_start..];
    validate_input(valid_rsi.len(), fastk_period)?;
    let mut raw_fastk = vec![f64::NAN; valid_rsi.len()];
    rolling_minmax_visit(valid_rsi, valid_rsi, fastk_period, |i, highest, lowest| {
        let range = highest - lowest;
        raw_fastk[i] = if range > crate::utils::TA_IS_ZERO_BANDWIDTH {
            (valid_rsi[i] - lowest) / range * 100.0
        } else {
            0.0
        };
    });

    let raw_start = rsi_start + fastk_period - 1;
    let fastd_values = crate::indicators::overlap::ma(
        &raw_fastk[fastk_period - 1..],
        fastd_period,
        fastd_ma_type,
    )?;
    let fastd_slice = fastd_values.as_slice().unwrap();
    let output_start = raw_start + fastd_period - 1;
    let mut fastk = vec![f64::NAN; input.len()];
    let mut fastd = vec![f64::NAN; input.len()];
    for i in output_start..input.len() {
        fastk[i] = raw_fastk[i - rsi_start];
    }
    for (offset, value) in fastd_slice.iter().enumerate() {
        fastd[raw_start + offset] = *value;
    }
    Ok(StochResult {
        k: Array1::from(fastk),
        d: Array1::from(fastd),
    })
}

/// Zero-copy STOCHRSI path.  RSI remains a small scratch series, while the
/// raw %K and public %K/%D outputs share the caller-owned buffers.
pub fn stochrsi_into(
    input: &[f64],
    rsi_period: usize,
    stoch_period: usize,
    fastk_period: usize,
    fastd_period: usize,
    out_k: &mut [f64],
    out_d: &mut [f64],
) -> Result<()> {
    if out_k.len() != input.len() || out_d.len() != input.len() {
        return Err(TaError::InvalidParameter {
            name: "output slices".to_string(),
            constraint: "must each have the same length as input".to_string(),
        });
    }
    if stoch_period == 0 || fastk_period == 0 || fastd_period == 0 {
        return Err(TaError::InvalidParameter {
            name: "stochastic periods".to_string(),
            constraint: "all periods must be greater than 0".to_string(),
        });
    }
    // RSI parks in the caller-owned %D buffer: pass two reads the series from
    // there while pass three overwrites it with %D, so the extra full-length
    // raw-%K scratch array this used to need is gone.
    rsi_into(input, rsi_period, out_d)?;
    let len = input.len();
    let window = stoch_period;
    let raw_start = rsi_period.saturating_add(window.saturating_sub(1));
    let k_start = raw_start.saturating_add(fastk_period.saturating_sub(1));
    let d_start = k_start.saturating_add(fastd_period.saturating_sub(1));

    // TA-Lib's common fast-K window is five bars. A stack ring keeps this pass
    // linear even when RSI swings make the previous cached extreme expire on
    // most bars; larger user-selected windows use the same queue body with a
    // power-of-two heap ring.
    if raw_start < len {
        const STACK_EXTREME_RING: usize = 32;
        let ring_len = window.next_power_of_two();
        let mut highest_heap;
        let mut highest_stack = [0usize; STACK_EXTREME_RING];
        let highest_indices = if ring_len <= STACK_EXTREME_RING {
            &mut highest_stack[..ring_len]
        } else {
            highest_heap = vec![0usize; ring_len];
            &mut highest_heap[..]
        };
        let mut lowest_heap;
        let mut lowest_stack = [0usize; STACK_EXTREME_RING];
        let lowest_indices = if ring_len <= STACK_EXTREME_RING {
            &mut lowest_stack[..ring_len]
        } else {
            lowest_heap = vec![0usize; ring_len];
            &mut lowest_heap[..]
        };
        let mut highest_queue = ExtremeIndexRing::new(highest_indices);
        let mut lowest_queue = ExtremeIndexRing::new(lowest_indices);
        let rsi_series: &[f64] = out_d;
        for i in rsi_period..len {
            let value = rsi_series[i];
            highest_queue.expire(i, window);
            lowest_queue.expire(i, window);
            if !value.is_nan() {
                highest_queue.push::<true>(rsi_series, i, value);
                lowest_queue.push::<false>(rsi_series, i, value);
            }
            if i >= raw_start {
                let highest = highest_queue.value_or(rsi_series, f64::NEG_INFINITY);
                let lowest = lowest_queue.value_or(rsi_series, f64::INFINITY);
                let range = highest - lowest;
                out_k[i] = if range > crate::utils::TA_IS_ZERO_BANDWIDTH {
                    (value - lowest) / range * 100.0
                } else {
                    0.0
                };
            }
        }
    }

    let mut k_sum = 0.0;
    const STACK_RING_PERIOD: usize = 32;
    let mut raw_heap;
    let mut raw_stack = [0.0; STACK_RING_PERIOD];
    let raw_ring = if fastk_period <= STACK_RING_PERIOD {
        &mut raw_stack[..fastk_period]
    } else {
        raw_heap = vec![0.0; fastk_period];
        &mut raw_heap[..]
    };
    let mut raw_pos = 0usize;
    let mut d_sum = 0.0;
    let mut d_heap;
    let mut d_stack = [0.0; STACK_RING_PERIOD];
    let d_ring = if fastd_period <= STACK_RING_PERIOD {
        &mut d_stack[..fastd_period]
    } else {
        d_heap = vec![0.0; fastd_period];
        &mut d_heap[..]
    };
    let mut d_pos = 0usize;
    for i in raw_start..len {
        let raw = out_k[i];
        k_sum += raw - raw_ring[raw_pos];
        raw_ring[raw_pos] = raw;
        raw_pos += 1;
        if raw_pos == fastk_period {
            raw_pos = 0;
        }
        if i >= k_start {
            let smoothed_k = k_sum / fastk_period as f64;
            out_k[i] = smoothed_k;
            d_sum += smoothed_k - d_ring[d_pos];
            d_ring[d_pos] = smoothed_k;
            d_pos += 1;
            if d_pos == fastd_period {
                d_pos = 0;
            }
        }
        if i >= d_start {
            out_d[i] = d_sum / fastd_period as f64;
        }
    }
    // The first `fastk_period - 1` raw values seed %K internally but are not
    // exposed as public %K values by TA-Lib.
    out_k[..k_start.min(len)].fill(f64::NAN);
    // %D's buffer doubled as the RSI scratch series above, so its own warm-up
    // prefix still holds RSI values rather than the NaN the contract promises.
    out_d[..d_start.min(len)].fill(f64::NAN);
    Ok(())
}

#[cfg(test)]
mod stochrsi_extreme_tests {
    use super::{stochrsi, ExtremeIndexRing};

    #[test]
    fn monotonic_ring_matches_rescans_with_ties_and_missing_values() {
        let mut values: Vec<f64> = (0..257)
            .map(|index| ((index * 17 % 31) as f64).sin())
            .collect();
        values[22] = values[21];
        values[40] = f64::NAN;
        values[91] = f64::NAN;

        for window in [1usize, 5, 32, 33] {
            let ring_len = window.next_power_of_two();
            let mut max_indices = vec![0usize; ring_len];
            let mut min_indices = vec![0usize; ring_len];
            let mut max_queue = ExtremeIndexRing::new(&mut max_indices);
            let mut min_queue = ExtremeIndexRing::new(&mut min_indices);
            for index in 0..values.len() {
                max_queue.expire(index, window);
                min_queue.expire(index, window);
                if !values[index].is_nan() {
                    max_queue.push::<true>(&values, index, values[index]);
                    min_queue.push::<false>(&values, index, values[index]);
                }
                if index + 1 >= window {
                    let start = index + 1 - window;
                    let expected_max = values[start..=index]
                        .iter()
                        .copied()
                        .filter(|value| !value.is_nan())
                        .fold(f64::NEG_INFINITY, f64::max);
                    let expected_min = values[start..=index]
                        .iter()
                        .copied()
                        .filter(|value| !value.is_nan())
                        .fold(f64::INFINITY, f64::min);
                    assert_eq!(max_queue.value_or(&values, f64::NEG_INFINITY), expected_max);
                    assert_eq!(min_queue.value_or(&values, f64::INFINITY), expected_min);
                }
            }
        }
    }

    #[test]
    fn oversized_window_does_not_allocate_or_overflow() {
        let input: Vec<f64> = (0..32).map(|index| 100.0 + index as f64).collect();
        let result = stochrsi(&input, 3, usize::MAX, 1, 1).unwrap();
        assert!(result.k.iter().all(|value| value.is_nan()));
        assert!(result.d.iter().all(|value| value.is_nan()));
    }
}
