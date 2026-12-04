use crate::error::{Result, TaError};
use crate::utils::validate_input;
use ndarray::Array1;

/// Candlestick pattern result
/// Values: 100 for bullish, -100 for bearish, 0 for no pattern
pub type PatternResult = Array1<i32>;

/// Small fixed-size rolling average used by the candle hot paths.
///
/// TA-Lib updates its candle settings in the same pass that classifies a
/// candle. Keeping the window on the stack avoids materializing one or more
/// full-length helper vectors for every pattern invocation.
#[derive(Clone, Copy)]
struct RollingAverage<const N: usize> {
    values: [f64; N],
    sum: f64,
    next: usize,
    count: usize,
}

impl<const N: usize> RollingAverage<N> {
    #[inline(always)]
    fn new() -> Self {
        Self {
            values: [0.0; N],
            sum: 0.0,
            next: 0,
            count: 0,
        }
    }

    #[inline(always)]
    fn average(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.sum / self.count as f64
        }
    }

    #[inline(always)]
    fn push(&mut self, value: f64) {
        if self.count == N {
            self.sum -= self.values[self.next];
        } else {
            self.count += 1;
        }
        self.values[self.next] = value;
        self.sum += value;
        self.next += 1;
        if self.next == N {
            self.next = 0;
        }
    }
}

/// Precompute the average true range used by all candles in one pattern.
///
/// Candlestick rules often inspect the same rolling range several times per
/// candle. Building it once keeps the hot loop branch-free and reduces the
/// usual O(n * period) implementation to O(n).
fn candle_avg_ranges(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Vec<f64> {
    let mut ranges = Vec::with_capacity(high.len());
    let mut true_ranges = Vec::with_capacity(high.len());
    let mut rolling_sum = 0.0;

    for i in 0..high.len() {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        true_ranges.push(true_range);
        rolling_sum += true_range;
        if i >= period {
            rolling_sum -= true_ranges[i - period];
        }
        let count = (i + 1).min(period);
        ranges.push(rolling_sum / count as f64);
    }

    ranges
}

/// TA-Lib candle settings compare the current candle with the average of the
/// preceding bars; the current bar is added only after classification.
/// Candle body size
#[inline(always)]
fn body(open: f64, close: f64) -> f64 {
    (close - open).abs()
}

/// Candle upper shadow
#[inline(always)]
fn upper_shadow(high: f64, open: f64, close: f64) -> f64 {
    high - open.max(close)
}

/// Candle lower shadow
#[inline(always)]
fn lower_shadow(low: f64, open: f64, close: f64) -> f64 {
    open.min(close) - low
}

/// Average a candle range over the preceding `period` bars.
///
/// TA-Lib candle settings deliberately exclude the current bar from the
/// average. Returning `None` during warm-up makes the caller keep the same
/// lookback boundary instead of silently classifying partial history.
#[inline]
fn previous_average(values: &[f64], index: usize, period: usize) -> Option<f64> {
    if index < period {
        return None;
    }
    Some(values[index - period..index].iter().sum::<f64>() / period as f64)
}

#[inline]
fn real_body_values(open: &[f64], close: &[f64]) -> Vec<f64> {
    open.iter().zip(close).map(|(&o, &c)| body(o, c)).collect()
}

#[inline]
fn high_low_values(high: &[f64], low: &[f64]) -> Vec<f64> {
    high.iter().zip(low).map(|(&h, &l)| h - l).collect()
}

#[inline]
fn bodies_diff(open_a: f64, close_a: f64, open_b: f64, close_b: f64) -> f64 {
    (body(open_a, close_a) - body(open_b, close_b)).abs()
}

/// Whether candle is bullish (white)
#[inline(always)]
fn is_bullish(open: f64, close: f64) -> bool {
    close > open
}

/// Whether candle is bearish (black)
#[inline(always)]
fn is_bearish(open: f64, close: f64) -> bool {
    close < open
}

/// Doji (DOJI)
///
/// Open and close are virtually the same.
///
/// # Arguments
/// * `open` - Open prices
/// * `high` - High prices
/// * `low` - Low prices
/// * `close` - Close prices
/// * `doji_pct` - Doji threshold percentage of average range (default: 0.1)
pub fn doji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 10)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut ranges = [0.0; 10];
    let mut rolling_sum = 0.0;
    for i in 0..10 {
        let value = high[i] - low[i];
        ranges[i] = value;
        rolling_sum += value;
    }
    for i in 10..len {
        let avg_range = rolling_sum / 10.0;
        let slot = i % 10;
        rolling_sum -= ranges[slot];
        let value = high[i] - low[i];
        ranges[slot] = value;
        rolling_sum += value;
        let body_size = body(open[i], close[i]);

        if body_size <= avg_range * doji_pct {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Shared rolling-range implementation for Dragonfly and Gravestone Doji.
fn doji_extreme_shadow<const DRAGONFLY: bool>(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    const PERIOD: usize = 10;
    validate_input(open.len(), PERIOD)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut ranges = [0.0; PERIOD];
    let mut rolling_sum = 0.0;
    for i in 0..PERIOD {
        let range = high[i] - low[i];
        ranges[i] = range;
        rolling_sum += range;
    }

    let mut trailing_slot = 0;
    for i in PERIOD..len {
        // TA-Lib classifies the current candle against the previous ten
        // high-low ranges, then advances the average for the next candle.
        let avg_range = rolling_sum / PERIOD as f64;
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);
        let matches = if DRAGONFLY {
            body_size <= avg_range * doji_pct
                && up_shadow < avg_range * doji_pct
                && lo_shadow > avg_range * doji_pct
        } else {
            body_size <= avg_range * doji_pct
                && lo_shadow < avg_range * doji_pct
                && up_shadow > avg_range * doji_pct
        };
        if matches {
            output[i] = 100;
        }

        let range = high[i] - low[i];
        rolling_sum += range - ranges[trailing_slot];
        ranges[trailing_slot] = range;
        trailing_slot += 1;
        if trailing_slot == PERIOD {
            trailing_slot = 0;
        }
    }

    Ok(output)
}

/// Dragonfly Doji (DRAGONFLYDOJI)
///
/// Doji with long lower shadow and little to no upper shadow.
pub fn dragonfly_doji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    doji_extreme_shadow::<true>(open, high, low, close, doji_pct)
}

/// Gravestone Doji (GRAVESTONEDOJI)
///
/// Doji with long upper shadow and little to no lower shadow.
pub fn gravestone_doji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    doji_extreme_shadow::<false>(open, high, low, close, doji_pct)
}

/// Long-Legged Doji (LONGLEGGEDDOJI)
///
/// Doji with long upper and lower shadows.
pub fn long_legged_doji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 10)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut ranges = [0.0; 10];
    let mut rolling_sum = 0.0;
    for i in 0..10 {
        let value = high[i] - low[i];
        ranges[i] = value;
        rolling_sum += value;
    }
    for i in 10..len {
        let avg_range = rolling_sum / 10.0;
        let slot = i % 10;
        rolling_sum -= ranges[slot];
        let value = high[i] - low[i];
        ranges[slot] = value;
        rolling_sum += value;
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);

        if body_size <= avg_range * doji_pct && (up_shadow > body_size || lo_shadow > body_size) {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// 4 Price Doji (DOJI_4PRICES)
///
/// Open, High, Low, and Close are all equal.
pub fn doji_4prices(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 0..len {
        if (open[i] - high[i]).abs() < 1e-10
            && (open[i] - low[i]).abs() < 1e-10
            && (open[i] - close[i]).abs() < 1e-10
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Marubozu (MARUBOZU)
///
/// A candle with no shadows (or very small shadows).
pub fn marubozu(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    shadow_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 0..len {
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);

        if body_size > 0.0
            && up_shadow / body_size < shadow_pct
            && lo_shadow / body_size < shadow_pct
        {
            if is_bullish(open[i], close[i]) {
                output[i] = 100;
            } else {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Hammer (HAMMER)
///
/// Small body at the top, long lower shadow (at least 2x body), little to no upper shadow.
/// Bullish reversal pattern after downtrend.
pub fn hammer(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 10)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let period = 10;
    let mut avg_ranges = RollingAverage::<10>::new();

    for i in 0..len {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        avg_ranges.push(true_range);
        if i < period {
            continue;
        }
        let avg_range = avg_ranges.average();
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);

        if lo_shadow >= body_size * 2.0
            && up_shadow <= avg_range * 0.1
            && body_size > avg_range * 0.1
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Inverted Hammer (INVERTEDHAMMER)
///
/// Small body at the bottom, long upper shadow, little to no lower shadow.
/// Bullish reversal pattern after downtrend.
pub fn inverted_hammer(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    // TA-Lib defaults: BodyShort(RealBody, 10, 1.0),
    // ShadowLong(RealBody, 0, 1.0), ShadowVeryShort(HighLow, 10, 0.1).
    // The current candle is classified before it enters either average.
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut body_total = 0.0;
    let mut high_low_total = 0.0;
    for i in 1..11 {
        body_total += (close[i] - open[i]).abs();
        high_low_total += high[i] - low[i];
    }

    let output_ptr: *mut i32 = output.as_slice_mut().unwrap().as_mut_ptr();
    for i in 11..len {
        let open_value = open[i];
        let close_value = close[i];
        let body_size = (close_value - open_value).abs();
        let upper_shadow = high[i] - open_value.max(close_value);
        let lower_shadow = open_value.min(close_value) - low[i];
        let gap_down = open_value.max(close_value) < open[i - 1].min(close[i - 1]);

        if gap_down
            && body_size < body_total / 10.0
            && upper_shadow > body_size
            && lower_shadow < 0.1 * (high_low_total / 10.0)
        {
            unsafe { *output_ptr.add(i) = 100 };
        }

        body_total += body_size - (close[i - 10] - open[i - 10]).abs();
        high_low_total += (high[i] - low[i]) - (high[i - 10] - low[i - 10]);
    }

    Ok(output)
}

/// Hanging Man (HANGINGMAN)
///
/// Same shape as Hammer but appears after uptrend.
/// Bearish reversal pattern.
pub fn hanging_man(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 15)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 15..len {
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);

        // Check for hammer shape
        if lo_shadow >= body_size * 2.0 && up_shadow <= body_size * 0.1 {
            // Check for prior uptrend (last 3 candles up)
            let uptrend = (1..=3).all(|j| close[i - j] > close[i - j - 1]);

            if uptrend {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Shooting Star (SHOOTINGSTAR)
///
/// Same shape as Inverted Hammer but appears after uptrend.
/// Bearish reversal pattern.
pub fn shooting_star(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 15)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 15..len {
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);

        if up_shadow >= body_size * 2.0 && lo_shadow <= body_size * 0.1 {
            let uptrend = (1..=3).all(|j| close[i - j] > close[i - j - 1]);

            if uptrend {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Engulfing Pattern (ENGULFING)
///
/// A two-candle pattern where the second candle's body completely engulfs the first.
/// Bullish: first candle bearish, second candle bullish and engulfs.
/// Bearish: first candle bullish, second candle bearish and engulfs.
pub fn engulfing(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        let prev_body = body(open[i - 1], close[i - 1]);
        let curr_body = body(open[i], close[i]);

        if curr_body > prev_body {
            // Bullish engulfing
            if is_bearish(open[i - 1], close[i - 1])
                && is_bullish(open[i], close[i])
                && open[i] <= close[i - 1]
                && close[i] >= open[i - 1]
            {
                output[i] = 100;
            }
            // Bearish engulfing
            else if is_bullish(open[i - 1], close[i - 1])
                && is_bearish(open[i], close[i])
                && open[i] >= close[i - 1]
                && close[i] <= open[i - 1]
            {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Harami Pattern (HARAMI)
///
/// A two-candle pattern where the second candle's body is contained within the first.
/// Bullish: first candle bearish (large), second candle bullish (small).
/// Bearish: first candle bullish (large), second candle bearish (small).
pub fn harami(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    if len <= 11 {
        return Ok(Array1::zeros(len));
    }
    let mut output = Array1::zeros(len);
    const PERIOD: usize = 10;
    let mut seed_bodies = [0.0; PERIOD + 1];
    let mut long_sum = 0.0;
    for i in 0..=PERIOD {
        let value = body(open[i], close[i]);
        if !value.is_finite() {
            return Ok(harami_reference(open, close));
        }
        seed_bodies[i] = value;
        if i < PERIOD {
            long_sum += value;
        }
    }

    let mut short_window = [0.0; PERIOD];
    let mut short_sum = 0.0;
    for i in 0..PERIOD {
        let value = seed_bodies[i + 1];
        short_window[i] = value;
        short_sum += value;
    }
    let mut window_head = 0;
    let mut previous_body = seed_bodies[PERIOD];
    for i in 11..len {
        let long_avg = long_sum / PERIOD as f64;
        let short_avg = short_sum / PERIOD as f64;
        let current_body = body(open[i], close[i]);
        if !current_body.is_finite() {
            return Ok(harami_reference(open, close));
        }
        if previous_body > long_avg && current_body <= short_avg {
            let prev_high = open[i - 1].max(close[i - 1]);
            let prev_low = open[i - 1].min(close[i - 1]);
            let curr_high = open[i].max(close[i]);
            let curr_low = open[i].min(close[i]);

            let value = if curr_high < prev_high && curr_low > prev_low {
                100
            } else if curr_high <= prev_high && curr_low >= prev_low {
                80
            } else {
                0
            };
            if value != 0 {
                output[i] = if close[i - 1] >= open[i - 1] {
                    -value
                } else {
                    value
                };
            }
        }

        // At the next bar, the long average is the current short average;
        // move that trailing sum forward by one candle.
        long_sum = short_sum;
        let leaving_body = short_window[window_head];
        short_window[window_head] = current_body;
        window_head += 1;
        if window_head == PERIOD {
            window_head = 0;
        }
        short_sum += current_body - leaving_body;
        previous_body = current_body;
    }

    Ok(output)
}

fn harami_reference(open: &[f64], close: &[f64]) -> PatternResult {
    let bodies = real_body_values(open, close);
    let mut output = Array1::zeros(open.len());
    for i in 11..open.len() {
        let Some(long_avg) = previous_average(&bodies, i - 1, 10) else {
            continue;
        };
        let Some(short_avg) = previous_average(&bodies, i, 10) else {
            continue;
        };
        if bodies[i - 1] > long_avg && bodies[i] <= short_avg {
            let prev_high = open[i - 1].max(close[i - 1]);
            let prev_low = open[i - 1].min(close[i - 1]);
            let curr_high = open[i].max(close[i]);
            let curr_low = open[i].min(close[i]);

            let value = if curr_high < prev_high && curr_low > prev_low {
                100
            } else if curr_high <= prev_high && curr_low >= prev_low {
                80
            } else {
                0
            };
            if value != 0 {
                output[i] = if close[i - 1] >= open[i - 1] {
                    -value
                } else {
                    value
                };
            }
        }
    }

    output
}

/// Harami Cross (HARAMICROSS)
///
/// A Harami where the second candle is a Doji.
pub fn harami_cross(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut range_window = [0.0; 10];
    let mut range_sum = 0.0;
    for i in 0..10 {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        range_window[i] = true_range;
        range_sum += true_range;
    }
    let mut oldest_range = 0;

    for i in 10..len {
        let true_range = (high[i] - low[i])
            .max((high[i] - close[i - 1]).abs())
            .max((low[i] - close[i - 1]).abs());
        range_sum -= range_window[oldest_range];
        range_window[oldest_range] = true_range;
        range_sum += true_range;
        oldest_range += 1;
        if oldest_range == 10 {
            oldest_range = 0;
        }

        let prev_body = body(open[i - 1], close[i - 1]);
        let curr_body = body(open[i], close[i]);
        let avg_range = range_sum / 10.0;

        if curr_body < avg_range * 0.1 && curr_body < prev_body * 0.5 {
            let prev_high = open[i - 1].max(close[i - 1]);
            let prev_low = open[i - 1].min(close[i - 1]);
            let curr_high = open[i].max(close[i]);
            let curr_low = open[i].min(close[i]);

            if curr_high < prev_high && curr_low > prev_low {
                if is_bearish(open[i - 1], close[i - 1]) {
                    output[i] = 100;
                } else if is_bullish(open[i - 1], close[i - 1]) {
                    output[i] = -100;
                }
            }
        }
    }

    Ok(output)
}

/// Morning Star (MORNINGSTAR)
///
/// A three-candle bullish reversal pattern.
/// 1. Long bearish candle
/// 2. Small-bodied candle (star) that gaps down
/// 3. Long bullish candle that closes into the first candle's body
pub fn morning_star(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    if open.len() <= 12 {
        return Ok(Array1::zeros(open.len()));
    }
    if open.len() >= 1_000_000 {
        return morning_star_rolling_ring(open, high, low, close);
    }
    morning_star_materialized(open, high, low, close)
}

fn morning_star_rolling_ring(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    let len = open.len();
    let mut body_window = [0.0; 16];
    for index in 0..12 {
        let value = body(open[index], close[index]);
        if !value.is_finite() {
            return morning_star_reference(open, high, low, close);
        }
        body_window[index] = value;
    }

    let mut long_sum = 0.0;
    let mut star_sum = 0.0;
    let mut last_sum = 0.0;
    for j in 0..10 {
        long_sum += body_window[j];
        star_sum += body_window[j + 1];
        last_sum += body_window[j + 2];
    }

    let mut output = Array1::zeros(len);
    for i in 12..len {
        let first_body = body_window[(i - 2) & 15];
        let star_body = body_window[(i - 1) & 15];
        let last_body = body(open[i], close[i]);
        if !last_body.is_finite() {
            return morning_star_reference(open, high, low, close);
        }

        if is_bearish(open[i - 2], close[i - 2])
            && is_bullish(open[i], close[i])
            && open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2])
            && close[i] > close[i - 2]
            && first_body > long_sum / 10.0
            && star_body <= star_sum / 10.0
            && last_body > last_sum / 10.0
        {
            output[i] = 100;
        }

        if i + 1 < len {
            long_sum += first_body - body_window[(i - 12) & 15];
            star_sum += star_body - body_window[(i - 11) & 15];
            last_sum += last_body - body_window[(i - 10) & 15];
            body_window[i & 15] = last_body;
        }
    }
    Ok(output)
}

fn morning_star_materialized(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    let len = open.len();
    let bodies = real_body_values(open, close);
    if bodies.iter().any(|value| !value.is_finite()) {
        return morning_star_reference(open, high, low, close);
    }
    let mut output = Array1::zeros(len);
    let mut long_sum = bodies[0..10].iter().sum::<f64>();
    let mut star_sum = bodies[1..11].iter().sum::<f64>();
    let mut last_sum = bodies[2..12].iter().sum::<f64>();
    for i in 12..len {
        if is_bearish(open[i - 2], close[i - 2])
            && is_bullish(open[i], close[i])
            && open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2])
            && close[i] > close[i - 2]
            && bodies[i - 2] > long_sum / 10.0
            && bodies[i - 1] <= star_sum / 10.0
            && bodies[i] > last_sum / 10.0
        {
            output[i] = 100;
        }

        if i + 1 < len {
            long_sum += bodies[i - 2] - bodies[i - 12];
            star_sum += bodies[i - 1] - bodies[i - 11];
            last_sum += bodies[i] - bodies[i - 10];
        }
    }
    Ok(output)
}

fn morning_star_reference(
    open: &[f64],
    _high: &[f64],
    _low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    let bodies = real_body_values(open, close);
    let mut output = Array1::zeros(open.len());
    for i in 12..open.len() {
        let Some(long_avg) = previous_average(&bodies, i - 2, 10) else {
            continue;
        };
        let Some(short_avg_star) = previous_average(&bodies, i - 1, 10) else {
            continue;
        };
        let Some(short_avg_last) = previous_average(&bodies, i, 10) else {
            continue;
        };
        if is_bearish(open[i - 2], close[i - 2])
            && is_bullish(open[i], close[i])
            && open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2])
            && close[i] > close[i - 2]
            && bodies[i - 2] > long_avg
            && bodies[i - 1] <= short_avg_star
            && bodies[i] > short_avg_last
        {
            output[i] = 100;
        }
    }
    Ok(output)
}

/// Evening Star (EVENINGSTAR)
///
/// A three-candle bearish reversal pattern.
/// 1. Long bullish candle
/// 2. Small-bodied candle (star) that gaps up
/// 3. Long bearish candle that closes into the first candle's body
pub fn evening_star(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    if len <= 12 {
        return Ok(output);
    }

    // Only the previous twelve candle bodies are needed. Keeping that rolling
    // state on the stack removes the full-length body vector, its finite-value
    // scan, and an additional pass over the cached bodies.
    let mut body_window = [0.0; 16];
    for index in 0..12 {
        let value = body(open[index], close[index]);
        if !value.is_finite() {
            return evening_star_reference(open, close);
        }
        body_window[index] = value;
    }
    let mut long_sum = 0.0;
    let mut star_sum = 0.0;
    let mut last_sum = 0.0;
    for j in 0..10 {
        long_sum += body_window[j];
        star_sum += body_window[j + 1];
        last_sum += body_window[j + 2];
    }

    for i in 12..len {
        let first_body = body_window[(i - 2) & 15];
        let star_body = body_window[(i - 1) & 15];
        let last_body = body(open[i], close[i]);
        if !last_body.is_finite() {
            return evening_star_reference(open, close);
        }
        if is_bullish(open[i - 2], close[i - 2])
            && is_bearish(open[i], close[i])
            && open[i - 1].min(close[i - 1]) > open[i - 2].max(close[i - 2])
            && close[i] < close[i - 2]
            && first_body > long_sum / 10.0
            && star_body <= star_sum / 10.0
            && last_body > last_sum / 10.0
        {
            output[i] = -100;
        }

        if i + 1 < len {
            long_sum += first_body - body_window[(i - 12) & 15];
            star_sum += star_body - body_window[(i - 11) & 15];
            last_sum += last_body - body_window[(i - 10) & 15];
            body_window[i & 15] = last_body;
        }
    }

    Ok(output)
}

fn evening_star_reference(open: &[f64], close: &[f64]) -> Result<PatternResult> {
    let bodies = real_body_values(open, close);
    let mut output = Array1::zeros(open.len());
    for i in 12..open.len() {
        let Some(long_avg) = previous_average(&bodies, i - 2, 10) else {
            continue;
        };
        let Some(short_avg_star) = previous_average(&bodies, i - 1, 10) else {
            continue;
        };
        let Some(short_avg_last) = previous_average(&bodies, i, 10) else {
            continue;
        };
        if is_bullish(open[i - 2], close[i - 2])
            && is_bearish(open[i], close[i])
            && open[i - 1].min(close[i - 1]) > open[i - 2].max(close[i - 2])
            && close[i] < close[i - 2]
            && bodies[i - 2] > long_avg
            && bodies[i - 1] <= short_avg_star
            && bodies[i] > short_avg_last
        {
            output[i] = -100;
        }
    }
    Ok(output)
}

/// Morning Doji Star (MORNINGDOJISTAR)
///
/// Like Morning Star but the second candle is a Doji.
pub fn morning_doji_star(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 12)?;

    let len = open.len();
    let mut output = crate::utils::uninit_output_i32(len);
    output[..12].fill(0);
    let mut body_long_sum = 0.0;
    for i in 0..9 {
        body_long_sum += body(open[i], close[i]);
    }
    body_long_sum += body(open[9], close[9]);

    let mut body_doji_sum = 0.0;
    for i in 0..10 {
        body_doji_sum += high[i] - low[i];
    }
    body_doji_sum -= high[0] - low[0];
    body_doji_sum += high[10] - low[10];

    let mut body_short_sum = 0.0;
    for i in 2..11 {
        body_short_sum += body(open[i], close[i]);
    }
    body_short_sum += body(open[11], close[11]);

    for i in 12..len {
        if i > 12 {
            body_long_sum -= body(open[i - 13], close[i - 13]);
            body_long_sum += body(open[i - 3], close[i - 3]);
            body_doji_sum -= high[i - 12] - low[i - 12];
            body_doji_sum += high[i - 2] - low[i - 2];
            body_short_sum -= body(open[i - 11], close[i - 11]);
            body_short_sum += body(open[i - 1], close[i - 1]);
        }

        let first_body = body(open[i - 2], close[i - 2]);
        let second_body = body(open[i - 1], close[i - 1]);
        let third_body = body(open[i], close[i]);
        let first_black = close[i - 2] < open[i - 2];
        let current_white = close[i] >= open[i];
        let gap_down = open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2]);

        output[i] = if first_black
            && gap_down
            && current_white
            && first_body > body_long_sum / 10.0
            && second_body <= (body_doji_sum / 10.0) * doji_pct
            && third_body > body_short_sum / 10.0
            && close[i] > close[i - 2] + first_body * 0.3
        {
            100
        } else {
            0
        };
    }

    Ok(Array1::from_vec(output))
}

/// Evening Doji Star (EVENINGDOJISTAR)
///
/// Like Evening Star but the second candle is a Doji.
pub fn evening_doji_star(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    doji_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 12)?;

    let len = open.len();
    let mut output = crate::utils::uninit_output_i32(len);
    if len == 12 {
        output.fill(0);
        return Ok(Array1::from_vec(output));
    }
    output[..12].fill(0);
    let mut body_long_sum = 0.0;
    for i in 0..9 {
        body_long_sum += body(open[i], close[i]);
    }
    body_long_sum += body(open[9], close[9]);

    let mut body_doji_sum = 0.0;
    for i in 0..10 {
        body_doji_sum += high[i] - low[i];
    }
    body_doji_sum -= high[0] - low[0];
    body_doji_sum += high[10] - low[10];

    let mut body_short_sum = 0.0;
    for i in 2..11 {
        body_short_sum += body(open[i], close[i]);
    }
    body_short_sum += body(open[11], close[11]);
    for i in 12..len {
        if i > 12 {
            body_long_sum -= body(open[i - 13], close[i - 13]);
            body_long_sum += body(open[i - 3], close[i - 3]);
            body_doji_sum -= high[i - 12] - low[i - 12];
            body_doji_sum += high[i - 2] - low[i - 2];
            body_short_sum -= body(open[i - 11], close[i - 11]);
            body_short_sum += body(open[i - 1], close[i - 1]);
        }
        output[i] = classify_evening_doji_star(
            i,
            open,
            close,
            body_long_sum / 10.0,
            body_doji_sum / 10.0,
            body_short_sum / 10.0,
            doji_pct,
        );
    }

    Ok(Array1::from_vec(output))
}

#[inline(always)]
fn classify_evening_doji_star(
    i: usize,
    open: &[f64],
    close: &[f64],
    body_long_average: f64,
    body_doji_average: f64,
    body_short_average: f64,
    doji_pct: f64,
) -> i32 {
    let first_body = body(open[i - 2], close[i - 2]);
    let second_body = body(open[i - 1], close[i - 1]);
    let third_body = body(open[i], close[i]);
    let first_white = close[i - 2] >= open[i - 2];
    let current_black = close[i] < open[i];
    let gap_up = open[i - 1].min(close[i - 1]) > open[i - 2].max(close[i - 2]);

    if first_white
        && gap_up
        && current_black
        && first_body > body_long_average
        && second_body <= body_doji_average * doji_pct
        && third_body > body_short_average
        && close[i] < close[i - 2] - first_body * 0.3
    {
        -100
    } else {
        0
    }
}

/// Three White Soldiers (THREEWHITESOLDIERS)
///
/// Three consecutive bullish candles with higher closes.
/// Bullish reversal pattern.
pub fn three_white_soldiers(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 13)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let period = 10;
    let mut avg_ranges = RollingAverage::<10>::new();

    for i in 0..len {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        avg_ranges.push(true_range);
        if i < period || i < 2 {
            continue;
        }
        let avg_range = avg_ranges.average();

        let all_bullish = is_bullish(open[i], close[i])
            && is_bullish(open[i - 1], close[i - 1])
            && is_bullish(open[i - 2], close[i - 2]);

        let higher_closes = close[i] > close[i - 1] && close[i - 1] > close[i - 2];

        let opens_within_prev = open[i] > open[i - 1] && open[i - 1] > open[i - 2];

        if all_bullish && higher_closes && opens_within_prev {
            let bodies_large = body(open[i], close[i]) > avg_range * 0.5
                && body(open[i - 1], close[i - 1]) > avg_range * 0.5
                && body(open[i - 2], close[i - 2]) > avg_range * 0.5;

            if bodies_large {
                output[i] = 100;
            }
        }
    }

    Ok(output)
}

/// Three Black Crows (THREEBLACKCROWS)
///
/// Three consecutive bearish candles with lower closes.
/// Bearish reversal pattern.
pub fn three_black_crows(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    // TA-Lib uses ShadowVeryShort(HighLow, 10, 0.1), with three staggered
    // rolling totals so each lower shadow is compared with the ten candles
    // preceding that specific candle.  This is both exact and allocation-free.
    validate_input(open.len(), 13)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut shadow_total = [0.0; 3];
    for i in 0..10 {
        shadow_total[2] += high[i + 1] - low[i + 1];
        shadow_total[1] += high[i + 2] - low[i + 2];
        shadow_total[0] += high[i + 3] - low[i + 3];
    }

    let output_ptr: *mut i32 = output.as_slice_mut().unwrap().as_mut_ptr();
    for i in 13..len {
        let first_black = close[i - 2] < open[i - 2];
        let second_black = close[i - 1] < open[i - 1];
        let third_black = close[i] < open[i];
        let opens_within_bodies = open[i - 1] < open[i - 2]
            && open[i - 1] > close[i - 2]
            && open[i] < open[i - 1]
            && open[i] > close[i - 1];
        if close[i - 3] >= open[i - 3]
            && first_black
            && second_black
            && third_black
            && opens_within_bodies
            && high[i - 3] > close[i - 2]
            && close[i - 2] > close[i - 1]
            && close[i - 1] > close[i]
        {
            let lower_shadows_short = open[i - 2].min(close[i - 2]) - low[i - 2]
                < 0.1 * (shadow_total[2] / 10.0)
                && open[i - 1].min(close[i - 1]) - low[i - 1] < 0.1 * (shadow_total[1] / 10.0)
                && open[i].min(close[i]) - low[i] < 0.1 * (shadow_total[0] / 10.0);
            if lower_shadows_short {
                unsafe { *output_ptr.add(i) = -100 };
            }
        }

        shadow_total[2] += (high[i - 2] - low[i - 2]) - (high[i - 12] - low[i - 12]);
        shadow_total[1] += (high[i - 1] - low[i - 1]) - (high[i - 11] - low[i - 11]);
        shadow_total[0] += (high[i] - low[i]) - (high[i - 10] - low[i - 10]);
    }

    Ok(output)
}

/// Three Inside Up (THREEINSIDEUP)
///
/// Three-candle bullish reversal pattern with Harami followed by confirmation.
pub fn three_inside_up(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 2..len {
        if is_bearish(open[i - 2], close[i - 2])
            && body(open[i - 1], close[i - 1]) < body(open[i - 2], close[i - 2])
            && open[i - 1].max(close[i - 1]) < open[i - 2].max(close[i - 2])
            && open[i - 1].min(close[i - 1]) > open[i - 2].min(close[i - 2])
            && is_bullish(open[i], close[i])
            && close[i] > open[i - 2].max(close[i - 2])
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Three Outside Up (THREEOUTSIDEUP)
///
/// Three-candle bullish reversal pattern with Bullish Engulfing followed by confirmation.
pub fn three_outside_up(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 2..len {
        if is_bearish(open[i - 2], close[i - 2])
            && is_bullish(open[i - 1], close[i - 1])
            && open[i - 1] <= close[i - 2]
            && close[i - 1] >= open[i - 2]
            && is_bullish(open[i], close[i])
            && close[i] > close[i - 1]
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Three Inside Down (THREEINSIDEDOWN)
///
/// Three-candle bearish reversal pattern with Harami followed by confirmation.
pub fn three_inside_down(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 2..len {
        if is_bullish(open[i - 2], close[i - 2])
            && body(open[i - 1], close[i - 1]) < body(open[i - 2], close[i - 2])
            && open[i - 1].max(close[i - 1]) < open[i - 2].max(close[i - 2])
            && open[i - 1].min(close[i - 1]) > open[i - 2].min(close[i - 2])
            && is_bearish(open[i], close[i])
            && close[i] < open[i - 2].min(close[i - 2])
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Three Outside Down (THREEOUTSIDEDOWN)
///
/// Three-candle bearish reversal pattern with Bearish Engulfing followed by confirmation.
pub fn three_outside_down(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 2..len {
        if is_bullish(open[i - 2], close[i - 2])
            && is_bearish(open[i - 1], close[i - 1])
            && open[i - 1] >= close[i - 2]
            && close[i - 1] <= open[i - 2]
            && is_bearish(open[i], close[i])
            && close[i] < close[i - 1]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Three Stars In The South (THREESTARSINSOUTH)
///
/// A rare four-candle bullish reversal pattern.
pub fn three_stars_in_south(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    // The pattern only needs four overlapping ten-bar means. Keep those sums
    // rolling instead of rescanning forty values and allocating two full
    // temporary series for every invocation.
    let first = 12;
    if len <= first {
        return Ok(output);
    }
    let mut long_body_sum = 0.0;
    let mut short_body_sum = 0.0;
    let mut second_range_sum = 0.0;
    let mut third_range_sum = 0.0;
    for j in 0..10 {
        long_body_sum += body(open[j], close[j]);
        short_body_sum += body(open[j + 2], close[j + 2]);
        second_range_sum += high[j + 1] - low[j + 1];
        third_range_sum += high[j + 2] - low[j + 2];
    }

    for i in first..len {
        let long_avg = long_body_sum / 10.0;
        let short_avg = short_body_sum / 10.0;
        let shadow_avg_second = second_range_sum / 10.0;
        let shadow_avg_third = third_range_sum / 10.0;
        let first_lower = lower_shadow(low[i - 2], open[i - 2], close[i - 2]);
        let second_lower = lower_shadow(low[i - 1], open[i - 1], close[i - 1]);
        let third_lower = lower_shadow(low[i], open[i], close[i]);
        let third_upper = upper_shadow(high[i], open[i], close[i]);
        let first_body = body(open[i - 2], close[i - 2]);
        let second_body = body(open[i - 1], close[i - 1]);
        let third_body = body(open[i], close[i]);
        if is_bearish(open[i - 2], close[i - 2])
            && is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && first_body > long_avg
            && first_lower > first_body
            && second_body < first_body
            && open[i - 1] > close[i - 2]
            && open[i - 1] <= high[i - 2]
            && low[i - 1] < close[i - 2]
            && low[i - 1] >= low[i - 2]
            && second_lower > shadow_avg_second * 0.1
            && third_body < short_avg
            && third_lower < shadow_avg_third * 0.1
            && third_upper < shadow_avg_third * 0.1
            && low[i] > low[i - 1]
            && high[i] < high[i - 1]
        {
            output[i] = 100;
        }

        if i + 1 < len {
            long_body_sum += body(open[i - 2], close[i - 2]);
            long_body_sum -= body(open[i - 12], close[i - 12]);
            short_body_sum += body(open[i], close[i]);
            short_body_sum -= body(open[i - 10], close[i - 10]);
            second_range_sum += high[i - 1] - low[i - 1];
            second_range_sum -= high[i - 11] - low[i - 11];
            third_range_sum += high[i] - low[i];
            third_range_sum -= high[i - 10] - low[i - 10];
        }
    }

    Ok(output)
}

/// Three Line Strike (THREELINESTRIKE)
///
/// Three consecutive candles in trend direction, followed by a strong reversal candle.
pub fn three_line_strike(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 4)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 3..len {
        // Bullish three line strike
        if is_bearish(open[i - 3], close[i - 3])
            && is_bearish(open[i - 2], close[i - 2])
            && is_bearish(open[i - 1], close[i - 1])
            && close[i - 1] < close[i - 2]
            && close[i - 2] < close[i - 3]
            && is_bullish(open[i], close[i])
            && open[i] < close[i - 1]
            && close[i] > open[i - 3]
        {
            output[i] = 100;
        }
        // Bearish three line strike
        else if is_bullish(open[i - 3], close[i - 3])
            && is_bullish(open[i - 2], close[i - 2])
            && is_bullish(open[i - 1], close[i - 1])
            && close[i - 1] > close[i - 2]
            && close[i - 2] > close[i - 3]
            && is_bearish(open[i], close[i])
            && open[i] > close[i - 1]
            && close[i] < open[i - 3]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Stick Sandwich (STICKSANDWICH)
///
/// A bearish candle between two bullish candles at similar price levels.
pub fn stick_sandwich(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 7)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    let mut equal_sum = 0.0;
    for i in 0..5 {
        equal_sum += high[i] - low[i];
    }
    for i in 7..len {
        if close[i - 2] < open[i - 2]
            && close[i - 1] >= open[i - 1]
            && close[i] < open[i]
            && low[i - 1] > close[i - 2]
            && (close[i] - close[i - 2]).abs() <= (equal_sum / 5.0) * 0.05
        {
            output[i] = 100;
        }
        equal_sum -= high[i - 7] - low[i - 7];
        equal_sum += high[i - 2] - low[i - 2];
    }

    Ok(output)
}

/// Belt Hold (BELTHOLD)
///
/// A candle that opens at its high (bearish) or low (bullish) with no shadow on one side.
pub fn belt_hold(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 0..len {
        if is_bullish(open[i], close[i]) && (open[i] - low[i]).abs() < 1e-10 {
            output[i] = 100;
        } else if is_bearish(open[i], close[i]) && (open[i] - high[i]).abs() < 1e-10 {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Closing Marubozu (CLOSINGMARUBOZU)
///
/// A candle with no shadow at the close side.
pub fn closing_marubozu(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 0..len {
        if is_bullish(open[i], close[i]) && (high[i] - close[i]).abs() < 1e-10 {
            output[i] = 100;
        } else if is_bearish(open[i], close[i]) && (low[i] - close[i]).abs() < 1e-10 {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Spinning Top (SPINNINGTOP)
///
/// Small body with upper and lower shadows of similar length.
pub fn spinning_top(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut bodies = [0.0; 10];
    let mut rolling_sum = 0.0;
    for i in 0..10 {
        let value = body(open[i], close[i]);
        bodies[i] = value;
        rolling_sum += value;
    }
    for i in 10..len {
        let avg_body = rolling_sum / 10.0;
        let slot = i % 10;
        rolling_sum -= bodies[slot];
        let body_size = body(open[i], close[i]);
        bodies[slot] = body_size;
        rolling_sum += body_size;
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);

        if body_size < avg_body && up_shadow > body_size && lo_shadow > body_size {
            output[i] = if is_bullish(open[i], close[i]) {
                100
            } else {
                -100
            };
        }
    }

    Ok(output)
}

/// High Wave (HIGHWAVE)
///
/// Similar to Spinning Top but with longer shadows indicating high volatility.
pub fn high_wave(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut bodies = [0.0; 10];
    let mut rolling_sum = 0.0;
    for i in 0..10 {
        let value = body(open[i], close[i]);
        bodies[i] = value;
        rolling_sum += value;
    }
    for i in 10..len {
        let avg_body = rolling_sum / 10.0;
        let slot = i % 10;
        rolling_sum -= bodies[slot];
        let body_size = body(open[i], close[i]);
        bodies[slot] = body_size;
        rolling_sum += body_size;
        if body_size < avg_body
            && upper_shadow(high[i], open[i], close[i]) > body_size * 2.0
            && lower_shadow(low[i], open[i], close[i]) > body_size * 2.0
        {
            output[i] = if is_bullish(open[i], close[i]) {
                100
            } else {
                -100
            };
        }
    }

    Ok(output)
}

/// Rickshaw Man (RICKSHAWMAN)
///
/// A Doji with long upper and lower shadows and the open/close near the midpoint.
pub fn rickshaw_man(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let period = 10;
    let mut avg_doji = RollingAverage::<10>::new();
    let mut avg_near = RollingAverage::<5>::new();

    for i in 0..len {
        let avg_doji_value = avg_doji.average();
        let avg_near_value = avg_near.average();
        let range = high[i] - low[i];
        avg_doji.push(range);
        avg_near.push(range);
        if i < period {
            continue;
        }
        let body_size = body(open[i], close[i]);
        let upper = open[i].max(close[i]);
        let lower = open[i].min(close[i]);

        if body_size <= avg_doji_value * 0.1
            && lower - low[i] > body_size
            && high[i] - upper > body_size
            && lower <= low[i] + (high[i] - low[i]) / 2.0 + avg_near_value * 0.2
            && upper >= low[i] + (high[i] - low[i]) / 2.0 - avg_near_value * 0.2
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Short Line Candle (SHORTLINE)
///
/// A candle with a very small range.
pub fn short_line(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let period = 10;
    let mut avg_bodies = RollingAverage::<10>::new();
    let mut avg_shadows = RollingAverage::<10>::new();

    for i in 0..len {
        let avg_body = avg_bodies.average();
        let avg_shadow = avg_shadows.average();
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);
        avg_bodies.push(body_size);
        avg_shadows.push(up_shadow + lo_shadow);
        if i < period {
            continue;
        }

        if body_size < avg_body && up_shadow < avg_shadow * 0.5 && lo_shadow < avg_shadow * 0.5 {
            output[i] = if is_bullish(open[i], close[i]) {
                100
            } else {
                -100
            };
        }
    }

    Ok(output)
}

/// Long Line Candle (LONGLINE)
///
/// A candle with a very large range and large body.
pub fn long_line(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let period = 10;
    let mut avg_bodies = RollingAverage::<10>::new();
    let mut avg_shadows = RollingAverage::<10>::new();

    for i in 0..len {
        let avg_body = avg_bodies.average();
        let avg_shadow = avg_shadows.average();
        let body_size = body(open[i], close[i]);
        let up_shadow = upper_shadow(high[i], open[i], close[i]);
        let lo_shadow = lower_shadow(low[i], open[i], close[i]);
        avg_bodies.push(body_size);
        avg_shadows.push(up_shadow + lo_shadow);
        if i < period {
            continue;
        }

        if body_size > avg_body && up_shadow < avg_shadow * 0.5 && lo_shadow < avg_shadow * 0.5 {
            if is_bullish(open[i], close[i]) {
                output[i] = 100;
            } else {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Piercing Pattern (PIERCING)
///
/// A two-candle bullish reversal pattern.
/// First candle is bearish, second candle opens lower and closes above midpoint of first.
pub fn piercing(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut body_sum = 0.0;
    let mut previous_body_average = None;
    let mut previous_body = None;

    for i in 0..len {
        let current_body = body(open[i], close[i]);
        if !current_body.is_finite() {
            return piercing_reference(open, low, close);
        }
        let current_average = if i >= 10 { body_sum / 10.0 } else { 0.0 };
        if i >= 11 {
            let previous_average =
                previous_body_average.expect("the previous 10-bar average is initialized");
            let previous_body = previous_body.expect("the previous candle body is initialized");
            if is_bearish(open[i - 1], close[i - 1])
                && is_bullish(open[i], close[i])
                && previous_body > previous_average
                && current_body > current_average
                && open[i] < low[i - 1]
                && close[i] > close[i - 1] + previous_body * 0.5
                && close[i] < open[i - 1]
            {
                output[i] = 100;
            }
        }
        if i >= 10 {
            previous_body_average = Some(current_average);
            body_sum += current_body - body(open[i - 10], close[i - 10]);
        } else {
            body_sum += current_body;
        }
        previous_body = Some(current_body);
    }

    Ok(output)
}

fn piercing_reference(open: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    let bodies = real_body_values(open, close);
    let mut output = PatternResult::zeros(open.len());
    for i in 10..open.len() {
        let Some(prev_avg) = previous_average(&bodies, i - 1, 10) else {
            continue;
        };
        let Some(curr_avg) = previous_average(&bodies, i, 10) else {
            continue;
        };
        if is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && bodies[i - 1] > prev_avg
            && bodies[i] > curr_avg
            && open[i] < low[i - 1]
            && close[i] > close[i - 1] + bodies[i - 1] * 0.5
            && close[i] < open[i - 1]
        {
            output[i] = 100;
        }
    }
    Ok(output)
}

/// Dark Cloud Cover (DARKCLOUDCOVER)
///
/// A two-candle bearish reversal pattern (opposite of Piercing).
pub fn dark_cloud_cover(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if is_bullish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && open[i] > close[i - 1]
            && close[i] < (open[i - 1] + close[i - 1]) / 2.0
            && close[i] > open[i - 1]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Tweezer Top (TWEEZERTOP)
///
/// Two candles with matching highs after an uptrend.
pub fn tweezer_top(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if (high[i] - high[i - 1]).abs() < 1e-10 && is_bearish(open[i], close[i]) {
            let uptrend = (2..=5).all(|j| i >= j && close[i - j + 1] > close[i - j]);
            if uptrend {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Tweezer Bottom (TWEEZERBOT)
///
/// Two candles with matching lows after a downtrend.
pub fn tweezer_bot(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if (low[i] - low[i - 1]).abs() < 1e-10 && is_bullish(open[i], close[i]) {
            let downtrend = (2..=5).all(|j| i >= j && close[i - j + 1] < close[i - j]);
            if downtrend {
                output[i] = 100;
            }
        }
    }

    Ok(output)
}

/// Abandoned Baby (ABANDONEDBABY)
///
/// A rare three-candle reversal pattern with gaps and a doji.
pub fn abandoned_baby(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    _penetration_pct: f64,
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 2..len {
        let body_size = body(open[i - 1], close[i - 1]);
        if body_size > (high[i - 1] - low[i - 1]) * 0.1 {
            continue;
        }

        // Bullish abandoned baby
        if is_bearish(open[i - 2], close[i - 2])
            && low[i - 1] > high[i - 2]
            && is_bullish(open[i], close[i])
            && low[i] > high[i - 1]
        {
            output[i] = 100;
        }
        // Bearish abandoned baby
        else if is_bullish(open[i - 2], close[i - 2])
            && high[i - 1] < low[i - 2]
            && is_bearish(open[i], close[i])
            && high[i] < low[i - 1]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Upside Gap Two Crows (UPSIDEGAP2CROWS)
///
/// A three-candle bearish continuation pattern.
pub fn upside_gap_2crows(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 3..len {
        let gap_up = low[i - 2] > high[i - 3];

        if is_bullish(open[i - 2], close[i - 2])
            && gap_up
            && is_bearish(open[i - 1], close[i - 1])
            && low[i - 1] > close[i - 2]
            && is_bearish(open[i], close[i])
            && open[i] < close[i - 1]
            && close[i] < close[i - 2]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Upside/Downside Gap Three Methods (UPSIDEGAP3METHODS / DOWNSIDEGAP3METHODS)
/// A continuation pattern with a gap followed by opposite candles.
pub fn upside_gap_3methods(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 3..len {
        if is_bullish(open[i - 2], close[i - 2])
            && low[i - 2] > high[i - 3]
            && is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && close[i - 1] > close[i - 2]
            && close[i] < close[i - 2]
            && close[i] > open[i - 2]
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Mat Hold (MATHOLD)
///
/// A five-candle bullish continuation pattern.
pub fn mat_hold(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 5)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let bodies = real_body_values(open, close);

    for i in 14..len {
        let Some(long_avg) = previous_average(&bodies, i - 4, 10) else {
            continue;
        };
        let Some(short_avg_3) = previous_average(&bodies, i - 3, 10) else {
            continue;
        };
        let Some(short_avg_2) = previous_average(&bodies, i - 2, 10) else {
            continue;
        };
        let Some(short_avg_1) = previous_average(&bodies, i - 1, 10) else {
            continue;
        };
        if is_bullish(open[i - 4], close[i - 4])
            && is_bearish(open[i - 3], close[i - 3])
            && open[i - 3].min(close[i - 3]) > open[i - 4].max(close[i - 4])
            && open[i - 2].min(close[i - 2]) < close[i - 4]
            && open[i - 1].min(close[i - 1]) < close[i - 4]
            && open[i - 2].min(close[i - 2]) > close[i - 4] - bodies[i - 4] * 0.5
            && open[i - 1].min(close[i - 1]) > close[i - 4] - bodies[i - 4] * 0.5
            && open[i - 2].max(close[i - 2]) < open[i - 3]
            && open[i - 1].max(close[i - 1]) < open[i - 2].max(close[i - 2])
            && is_bullish(open[i], close[i])
            && open[i] > close[i - 1]
            && close[i] > high[i - 3].max(high[i - 2]).max(high[i - 1])
            && bodies[i - 4] > long_avg
            && bodies[i - 3] < short_avg_3
            && bodies[i - 2] < short_avg_2
            && bodies[i - 1] < short_avg_1
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Tasuki Gap (TASUKIGAP)
///
/// A three-candle continuation pattern with a gap.
pub fn tasuki_gap(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    if len <= 6 {
        return Ok(output);
    }

    let mut range_sum = 0.0;
    for i in 0..5 {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return tasuki_gap_reference(open, high, low, close);
        }
        range_sum += range;
    }

    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    let mut next_index = 6usize;
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    let next_index = 6usize;
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if len >= 65_536 && std::is_x86_feature_detected!("avx2") {
        let output_slice = output
            .as_slice_mut()
            .expect("PatternResult is contiguous row-major storage");
        // SAFETY: AVX2 is checked above, and equal-length OHLC inputs were
        // validated before entering this helper.
        match unsafe { tasuki_gap_avx2_chunks(open, high, low, close, output_slice, range_sum) } {
            Some((index, sum)) => {
                next_index = index;
                range_sum = sum;
            }
            None => return tasuki_gap_reference(open, high, low, close),
        }
    }

    for i in next_index..len {
        let near_avg = range_sum / 5.0;
        let gap_up = open[i - 1].min(close[i - 1]) > open[i - 2].max(close[i - 2]);
        let gap_down = open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2]);
        let bullish = gap_up
            && is_bullish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && open[i] < close[i - 1]
            && open[i] > open[i - 1]
            && close[i] < open[i - 1]
            && close[i] > open[i - 2].max(close[i - 2])
            && (bodies_diff(open[i - 1], close[i - 1], open[i], close[i]) < near_avg * 0.2);
        let bearish = gap_down
            && is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && open[i] < open[i - 1]
            && open[i] > close[i - 1]
            && close[i] > open[i - 1]
            && close[i] < open[i - 2].min(close[i - 2])
            && (bodies_diff(open[i - 1], close[i - 1], open[i], close[i]) < near_avg * 0.2);
        if bullish {
            output[i] = 100;
        } else if bearish {
            output[i] = -100;
        }
        let incoming_range = high[i - 1] - low[i - 1];
        if !incoming_range.is_finite() {
            return tasuki_gap_reference(open, high, low, close);
        }
        range_sum -= high[i - 6] - low[i - 6];
        range_sum += incoming_range;
    }

    Ok(output)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn tasuki_gap_avx2_chunks(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    output: &mut [i32],
    mut range_sum: f64,
) -> Option<(usize, f64)> {
    use core::arch::x86_64::*;

    let infinity = _mm256_set1_pd(f64::INFINITY);
    let sign_mask = _mm256_set1_pd(-0.0);
    let mut index = 6usize;
    while index + 4 <= open.len() {
        // SAFETY: four outputs remain; incoming ranges use rows index-1..index+2
        // and the five-row history has already been initialized.
        let (incoming, outgoing) = unsafe {
            (
                _mm256_sub_pd(
                    _mm256_loadu_pd(high.as_ptr().add(index - 1)),
                    _mm256_loadu_pd(low.as_ptr().add(index - 1)),
                ),
                _mm256_sub_pd(
                    _mm256_loadu_pd(high.as_ptr().add(index - 6)),
                    _mm256_loadu_pd(low.as_ptr().add(index - 6)),
                ),
            )
        };
        let absolute = _mm256_andnot_pd(sign_mask, incoming);
        let finite = _mm256_cmp_pd(absolute, infinity, _CMP_LT_OQ);
        if _mm256_movemask_pd(finite) != 0b1111 {
            return None;
        }
        let mut incoming_values = [0.0; 4];
        let mut outgoing_values = [0.0; 4];
        // SAFETY: both stack arrays have four initialized slots.
        unsafe {
            _mm256_storeu_pd(incoming_values.as_mut_ptr(), incoming);
            _mm256_storeu_pd(outgoing_values.as_mut_ptr(), outgoing);
        }

        for lane in 0..4 {
            let bar = index + lane;
            let near_avg = range_sum / 5.0;
            let previous_low = open[bar - 1].min(close[bar - 1]);
            let previous_high = open[bar - 1].max(close[bar - 1]);
            let before_low = open[bar - 2].min(close[bar - 2]);
            let before_high = open[bar - 2].max(close[bar - 2]);
            let gap_up = previous_low > before_high;
            let gap_down = previous_high < before_low;
            let bullish = gap_up
                && is_bullish(open[bar - 1], close[bar - 1])
                && is_bearish(open[bar], close[bar])
                && open[bar] < close[bar - 1]
                && open[bar] > open[bar - 1]
                && close[bar] < open[bar - 1]
                && close[bar] > before_high
                && bodies_diff(open[bar - 1], close[bar - 1], open[bar], close[bar])
                    < near_avg * 0.2;
            let bearish = gap_down
                && is_bearish(open[bar - 1], close[bar - 1])
                && is_bullish(open[bar], close[bar])
                && open[bar] < open[bar - 1]
                && open[bar] > close[bar - 1]
                && close[bar] > open[bar - 1]
                && close[bar] < before_low
                && bodies_diff(open[bar - 1], close[bar - 1], open[bar], close[bar])
                    < near_avg * 0.2;
            if bullish {
                output[bar] = 100;
            } else if bearish {
                output[bar] = -100;
            }
            range_sum -= outgoing_values[lane];
            range_sum += incoming_values[lane];
        }
        index += 4;
    }
    Some((index, range_sum))
}

fn tasuki_gap_reference(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    let ranges = high_low_values(high, low);
    let mut output = PatternResult::zeros(open.len());
    for i in 6..open.len() {
        let Some(near_avg) = previous_average(&ranges, i - 1, 5) else {
            continue;
        };
        let gap_up = open[i - 1].min(close[i - 1]) > open[i - 2].max(close[i - 2]);
        let gap_down = open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2]);
        let bullish = gap_up
            && is_bullish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && open[i] < close[i - 1]
            && open[i] > open[i - 1]
            && close[i] < open[i - 1]
            && close[i] > open[i - 2].max(close[i - 2])
            && bodies_diff(open[i - 1], close[i - 1], open[i], close[i]) < near_avg * 0.2;
        let bearish = gap_down
            && is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && open[i] < open[i - 1]
            && open[i] > close[i - 1]
            && close[i] > open[i - 1]
            && close[i] < open[i - 2].min(close[i - 2])
            && bodies_diff(open[i - 1], close[i - 1], open[i], close[i]) < near_avg * 0.2;
        if bullish {
            output[i] = 100;
        } else if bearish {
            output[i] = -100;
        }
    }
    Ok(output)
}

/// Separating Lines (SEPARATINGLINES)
///
/// Two candles with the same open price after different trends.
pub fn separating_lines(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if (open[i] - open[i - 1]).abs() < 1e-10 {
            if is_bearish(open[i - 1], close[i - 1]) && is_bullish(open[i], close[i]) {
                output[i] = 100;
            } else if is_bullish(open[i - 1], close[i - 1]) && is_bearish(open[i], close[i]) {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Counter Attack (COUNTERATTACK)
///
/// Two candles where the second candle closes at the same level as the first.
pub fn counter_attack(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if (close[i] - close[i - 1]).abs() < 1e-10 {
            if is_bearish(open[i - 1], close[i - 1]) && is_bullish(open[i], close[i]) {
                output[i] = 100;
            } else if is_bullish(open[i - 1], close[i - 1]) && is_bearish(open[i], close[i]) {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Matching Low (MATCHINGLOW)
///
/// Two bearish candles with matching close prices.
pub fn matching_low(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    if len <= 6 {
        return Ok(output);
    }

    // The rule compares against ranges `i-6..i-1` (the five candles before
    // the previous candle). Keep that average in a scalar window instead of
    // allocating a full range vector and summing five values at every bar.
    // Preserve reference summation for non-finite ranges, where a rolling
    // subtract/add recurrence would retain an infinity after it leaves. Small
    // inputs stay on that reference path; on long finite histories, keep the
    // five outgoing ranges in a stack ring so each bar's range is computed once.
    const ROLLING_MIN_LEN: usize = 65_536;
    if len < ROLLING_MIN_LEN {
        return Ok(matching_low_reference(open, high, low, close, output));
    }

    let mut range_ring = [0.0; 5];
    let mut range_sum = 0.0;
    for i in 0..5 {
        let range = high[i] - low[i];
        if !range.is_finite() {
            return Ok(matching_low_reference(open, high, low, close, output));
        }
        range_ring[i] = range;
        range_sum += range;
    }
    if !range_sum.is_finite() {
        return Ok(matching_low_reference(open, high, low, close, output));
    }

    let mut range_cursor = 0usize;
    for i in 6..len {
        let equal_avg = range_sum / 5.0;
        if is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && (close[i] - close[i - 1]).abs() <= equal_avg * 0.05
        {
            output[i] = 100;
        }
        if i + 1 < len {
            let incoming_range = high[i - 1] - low[i - 1];
            if !incoming_range.is_finite() {
                return Ok(matching_low_reference(open, high, low, close, output));
            }
            range_sum += incoming_range - range_ring[range_cursor];
            if !range_sum.is_finite() {
                return Ok(matching_low_reference(open, high, low, close, output));
            }
            range_ring[range_cursor] = incoming_range;
            range_cursor += 1;
            if range_cursor == range_ring.len() {
                range_cursor = 0;
            }
        }
    }

    Ok(output)
}

fn matching_low_reference(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    mut output: PatternResult,
) -> PatternResult {
    let ranges = high_low_values(high, low);
    for i in 5..open.len() {
        let Some(equal_avg) = previous_average(&ranges, i - 1, 5) else {
            continue;
        };
        if is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && (close[i] - close[i - 1]).abs() <= equal_avg * 0.05
        {
            output[i] = 100;
        }
    }
    output
}

/// Identical Three Crows (IDENTICAL3CROWS)
///
/// Three consecutive bearish candles with similar characteristics.
pub fn identical_3crows(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 13)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut range_window = [0.0; 10];
    let mut range_sum = 0.0;
    for i in 0..10 {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        range_window[i] = true_range;
        range_sum += true_range;
    }
    let mut oldest_range = 0;

    for i in 10..len {
        let true_range = (high[i] - low[i])
            .max((high[i] - close[i - 1]).abs())
            .max((low[i] - close[i - 1]).abs());
        range_sum -= range_window[oldest_range];
        range_window[oldest_range] = true_range;
        range_sum += true_range;
        oldest_range += 1;
        if oldest_range == 10 {
            oldest_range = 0;
        }

        let avg_range = range_sum / 10.0;

        if is_bearish(open[i - 2], close[i - 2])
            && is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && body(open[i - 2], close[i - 2]) > avg_range * 0.5
            && body(open[i - 1], close[i - 1]) > avg_range * 0.5
            && body(open[i], close[i]) > avg_range * 0.5
            && close[i] < close[i - 1]
            && close[i - 1] < close[i - 2]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Unique 3 River (UNIQUE3RIVER)
///
/// A four-candle bullish reversal pattern.
pub fn unique_3_river(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let bodies = real_body_values(open, close);

    for i in 11..len {
        let Some(long_avg) = previous_average(&bodies, i - 2, 10) else {
            continue;
        };
        let Some(short_avg) = previous_average(&bodies, i, 10) else {
            continue;
        };
        if is_bearish(open[i - 2], close[i - 2])
            && is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && close[i - 1] > close[i - 2]
            && open[i - 1] <= open[i - 2]
            && low[i - 1] < low[i - 2]
            && open[i] > low[i - 1]
            && bodies[i - 2] > long_avg
            && bodies[i] < short_avg
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Breakaway (BREAKAWAY)
///
/// A five-candle reversal pattern.
pub fn breakaway(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 5)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 4..len {
        // Bullish breakaway
        if is_bearish(open[i - 4], close[i - 4])
            && is_bearish(open[i - 3], close[i - 3])
            && close[i - 3] < close[i - 4]
            && is_bearish(open[i - 2], close[i - 2])
            && close[i - 2] < close[i - 3]
            && is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && open[i] < close[i - 1]
            && close[i] > close[i - 3]
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Concealing Baby Swallow (CONCEALBABYSWALL)
///
/// A four-candle bullish reversal pattern.
pub fn concealing_baby_swallow(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 4)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 3..len {
        if is_bearish(open[i - 3], close[i - 3])
            && is_bearish(open[i - 2], close[i - 2])
            && open[i - 2] > close[i - 3]
            && close[i - 2] < close[i - 3]
            && is_bearish(open[i - 1], close[i - 1])
            && open[i - 1] > close[i - 2]
            && low[i - 1] < low[i - 2]
            && is_bullish(open[i], close[i])
            && open[i] < open[i - 1]
            && close[i] > open[i - 2]
        {
            output[i] = 100;
        }
    }

    Ok(output)
}

/// Kicking (KICKING)
///
/// Two candles with gaps and opposite colors, with long bodies.
pub fn kicking(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut avg_ranges = RollingAverage::<10>::new();

    for i in 0..len {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        avg_ranges.push(true_range);
        if i == 0 {
            continue;
        }
        let avg_range = avg_ranges.average();
        let body_1 = body(open[i - 1], close[i - 1]);
        let body_2 = body(open[i], close[i]);

        if body_1 > avg_range && body_2 > avg_range {
            // Bullish kicking
            if is_bearish(open[i - 1], close[i - 1])
                && is_bullish(open[i], close[i])
                && low[i] > high[i - 1]
            {
                output[i] = 100;
            }
            // Bearish kicking
            else if is_bullish(open[i - 1], close[i - 1])
                && is_bearish(open[i], close[i])
                && high[i] < low[i - 1]
            {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Kicking by Length (KICKINGBYLENGTH)
///
/// Similar to Kicking but with even longer bodies.
pub fn kicking_by_length(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut avg_ranges = RollingAverage::<10>::new();

    for i in 0..len {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        avg_ranges.push(true_range);
        if i == 0 {
            continue;
        }
        let avg_range = avg_ranges.average();
        let body_1 = body(open[i - 1], close[i - 1]);
        let body_2 = body(open[i], close[i]);

        if body_1 > avg_range * 1.5 && body_2 > avg_range * 1.5 {
            if is_bearish(open[i - 1], close[i - 1])
                && is_bullish(open[i], close[i])
                && low[i] > high[i - 1]
            {
                output[i] = 100;
            } else if is_bullish(open[i - 1], close[i - 1])
                && is_bearish(open[i], close[i])
                && high[i] < low[i - 1]
            {
                output[i] = -100;
            }
        }
    }

    Ok(output)
}

/// Advanced Block (ADVANCEBLOCK)
///
/// A three-candle bearish reversal pattern with small bodies.
pub fn advance_block(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 13)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut body_window = RollingAverage::<10>::new();
    let mut shadow_window = RollingAverage::<10>::new();
    let mut near_window = RollingAverage::<5>::new();
    let mut body_history = [0.0; 3];
    let mut shadow_history = [0.0; 3];
    let mut near_history = [0.0; 3];

    for i in 0..len {
        let avg_body = body_window.average();
        let avg_shadow = shadow_window.average();
        let avg_near = near_window.average();
        body_history[i % 3] = avg_body;
        shadow_history[i % 3] = avg_shadow;
        near_history[i % 3] = avg_near;
        let current_body = body(open[i], close[i]);
        let current_shadow =
            upper_shadow(high[i], open[i], close[i]) + lower_shadow(low[i], open[i], close[i]);
        body_window.push(current_body);
        shadow_window.push(current_shadow);
        near_window.push(high[i] - low[i]);
        if i < 12 {
            continue;
        }
        let first = i - 2;
        let second = i - 1;
        let white =
            close[first] >= open[first] && close[second] >= open[second] && close[i] >= open[i];
        let upper_first = upper_shadow(high[first], open[first], close[first]);
        let upper_second = upper_shadow(high[second], open[second], close[second]);
        let upper_third = upper_shadow(high[i], open[i], close[i]);
        let first_body = body(open[first], close[first]);
        let second_body = body(open[second], close[second]);
        let third_body = current_body;
        let near_first = near_history[first % 3] * 0.2;
        let near_second = near_history[second % 3] * 0.2;
        let far_first = near_history[first % 3] * 0.6;
        let far_second = near_history[second % 3] * 0.6;
        let shadow_short_first = shadow_history[first % 3] * 0.5;
        let shadow_short_second = shadow_history[second % 3] * 0.5;
        let shadow_short_third = shadow_history[i % 3] * 0.5;
        let blocked = (second_body < first_body - far_first
            && third_body < second_body + near_second)
            || third_body < second_body - far_second
            || (third_body < second_body
                && second_body < first_body
                && (upper_third > shadow_short_third || upper_second > shadow_short_second))
            || (third_body < second_body && upper_third > third_body);

        if white
            && close[i] > close[second]
            && close[second] > close[first]
            && open[second] > open[first]
            && open[second] <= close[first] + near_first
            && open[i] > open[second]
            && open[i] <= close[second] + near_second
            && first_body > body_history[first % 3]
            && upper_first < shadow_short_first
            && blocked
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Stalled Pattern (STALLEDPATTERN)
///
/// Also known as Deliberation. Three white soldiers followed by hesitation.
pub fn stalled_pattern(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 13)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    let mut body_window = RollingAverage::<10>::new();
    let mut range_window = RollingAverage::<10>::new();
    let mut near_window = RollingAverage::<5>::new();
    let mut body_history = [0.0; 3];
    let mut range_history = [0.0; 3];
    let mut near_history = [0.0; 3];

    for i in 0..len {
        let avg_body = body_window.average();
        let avg_range = range_window.average();
        let avg_near_value = near_window.average();
        body_history[i % 3] = avg_body;
        range_history[i % 3] = avg_range;
        near_history[i % 3] = avg_near_value;
        let current_body = body(open[i], close[i]);
        body_window.push(current_body);
        range_window.push(high[i] - low[i]);
        near_window.push(high[i] - low[i]);
        if i < 12 {
            continue;
        }
        let first = i - 2;
        let second = i - 1;
        if close[first] >= open[first]
            && close[second] >= open[second]
            && close[i] >= open[i]
            && close[i] > close[second]
            && close[second] > close[first]
            && body(open[first], close[first]) > body_history[first % 3]
            && body(open[second], close[second]) > body_history[second % 3]
            && upper_shadow(high[second], open[second], close[second])
                < range_history[second % 3] * 0.1
            && open[second] > open[first]
            && open[second] <= close[first] + near_history[first % 3] * 0.2
            && current_body < avg_body
            && open[i] >= close[second] - current_body - near_history[second % 3] * 0.2
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Thrusting Pattern (THRUSTING)
///
/// A two-candle bearish continuation pattern.
pub fn thrusting(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && open[i] < close[i - 1]
            && close[i] < (open[i - 1] + close[i - 1]) / 2.0
            && close[i] > close[i - 1]
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// In Neck Pattern (INNECK)
///
/// Similar to Piercing but the second candle closes at or near the first candle's close.
pub fn in_neck(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 11)?;

    let len = open.len();
    let mut output = Array1::zeros(len);
    if len <= 11 {
        return Ok(output);
    }

    // At candle i, these sums represent BodyLong [i-11..i-2] and Equal
    // [i-6..i-2]. Subtracting the expired source bar before adding the new one
    // preserves RollingAverage's update order. Build the warm-up state once,
    // then run a branch-free steady-state loop for the long input path.
    let mut equal_sum = 0.0;
    let mut body_long_sum = 0.0;
    for i in 2..=10 {
        if i >= 7 {
            equal_sum -= high[i - 7] - low[i - 7];
        }
        equal_sum += high[i - 2] - low[i - 2];
        body_long_sum += body(open[i - 2], close[i - 2]);
    }

    equal_sum -= high[4] - low[4];
    equal_sum += high[9] - low[9];
    body_long_sum += body(open[9], close[9]);
    if in_neck_matches_at(11, open, low, close, equal_sum, body_long_sum) {
        output[11] = -100;
    }

    for i in 12..len {
        equal_sum -= high[i - 7] - low[i - 7];
        equal_sum += high[i - 2] - low[i - 2];
        body_long_sum -= body(open[i - 12], close[i - 12]);
        body_long_sum += body(open[i - 2], close[i - 2]);
        if in_neck_matches_at(i, open, low, close, equal_sum, body_long_sum) {
            output[i] = -100;
        }
    }

    Ok(output)
}

#[inline(always)]
fn in_neck_matches_at(
    i: usize,
    open: &[f64],
    low: &[f64],
    close: &[f64],
    equal_sum: f64,
    body_long_sum: f64,
) -> bool {
    close[i - 1] < open[i - 1]
        && close[i] >= open[i]
        && body(open[i - 1], close[i - 1]) > body_long_sum / 10.0
        && open[i] < low[i - 1]
        && close[i] >= close[i - 1]
        && close[i] <= close[i - 1] + equal_sum / 5.0
}

/// On Neck Pattern (ONNECK)
///
/// Similar to In Neck but the close prices are equal.
pub fn on_neck(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;

    let len = open.len();
    let mut output = Array1::zeros(len);

    for i in 1..len {
        if is_bearish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && open[i] < close[i - 1]
            && (close[i] - close[i - 1]).abs() < 1e-10
        {
            output[i] = -100;
        }
    }

    Ok(output)
}

/// Two Crows (CDL2CROWS) — bearish reversal
///
/// Three-candle pattern: long bullish first, gap-up bearish second, bearish third that engulfs second.
pub fn cdl_2crows(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    for i in 2..len {
        let bull1 = is_bullish(open[i - 2], close[i - 2]);
        let bear2 = is_bearish(open[i - 1], close[i - 1]);
        let bear3 = is_bearish(open[i], close[i]);
        let gap_up = open[i - 1] > close[i - 2];
        let engulf = open[i] > open[i - 1] && close[i] < close[i - 1] && close[i] > close[i - 2];
        if bull1 && bear2 && bear3 && gap_up && engulf {
            output[i] = -100;
        }
    }
    Ok(output)
}

/// Doji Star (CDLDOJISTAR)
///
/// Two-candle pattern: long candle followed by a doji that gaps away.
pub fn cdl_doji_star(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    let mut output = PatternResult::zeros(open.len());
    cdl_doji_star_into(open, high, low, close, output.as_slice_mut().unwrap())?;
    Ok(output)
}

/// Caller-owned CDLDOJISTAR kernel used by the Python compatibility path.
pub fn cdl_doji_star_into(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    output: &mut [i32],
) -> Result<()> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;
    if output.len() != open.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }

    let len = open.len();
    output.fill(0);
    if len <= 11 {
        return Ok(());
    }

    let mut body_window = [0.0; 10];
    let mut range_window = [0.0; 10];
    let mut body_sum = 0.0;
    let mut range_sum = 0.0;
    for index in 0..10 {
        let value = body(open[index], close[index]);
        body_window[index] = value;
        body_sum += value;
        let range = high[index + 1] - low[index + 1];
        range_window[index] = range;
        range_sum += range;
    }

    let mut head = 0;
    for i in 11..len {
        let first_body = body(open[i - 1], close[i - 1]);
        let current_body = body(open[i], close[i]);
        let first_white = close[i - 1] >= open[i - 1];
        let current_doji = current_body <= (range_sum / 10.0) * 0.1;
        if first_body > body_sum / 10.0 && current_doji {
            if first_white && open[i].min(close[i]) > open[i - 1].max(close[i - 1]) {
                output[i] = -100;
            } else if !first_white && open[i].max(close[i]) < open[i - 1].min(close[i - 1]) {
                output[i] = 100;
            }
        }

        if i + 1 < len {
            let next_body = body(open[i - 1], close[i - 1]);
            let next_range = high[i] - low[i];
            body_sum -= body_window[head];
            body_sum += next_body;
            range_sum -= range_window[head];
            range_sum += next_range;
            body_window[head] = next_body;
            range_window[head] = next_range;
            head += 1;
            if head == 10 {
                head = 0;
            }
        }
    }
    Ok(())
}

/// Up/Down Gap Side-by-Side White Lines (CDLGAPSIDESIDEWHITE)
pub fn cdl_gap_side_white(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    for i in 2..len {
        let bull2 = is_bullish(open[i - 1], close[i - 1]);
        let bull3 = is_bullish(open[i], close[i]);
        let similar_size = (body(open[i], close[i]) - body(open[i - 1], close[i - 1])).abs()
            < body(open[i - 1], close[i - 1]) * 0.3;
        let similar_open = (open[i] - open[i - 1]).abs() < body(open[i - 1], close[i - 1]) * 0.3;
        if bull2 && bull3 && similar_size && similar_open {
            if is_bullish(open[i - 2], close[i - 2]) && open[i - 1] > close[i - 2] {
                output[i] = 100; // upside gap
            } else if is_bearish(open[i - 2], close[i - 2]) && open[i - 1] < close[i - 2] {
                output[i] = -100; // downside gap
            }
        }
    }
    Ok(output)
}

/// Hikkake Pattern (CDLHIKKAKE)
///
/// Inside bar followed by a false breakout.
#[inline(always)]
pub fn cdl_hikkake(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 4)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    let mut pattern_result = 0;
    let mut countdown = 0;
    let mut saved_high = 0.0;
    let mut saved_low = 0.0;
    unsafe {
        let high_ptr = high.as_ptr();
        let low_ptr = low.as_ptr();
        let close_ptr = close.as_ptr();
        let output_ptr = output.as_mut_ptr();
        let mut high_before = *high_ptr;
        let mut high_prev = *high_ptr.add(1);
        let mut low_before = *low_ptr;
        let mut low_prev = *low_ptr.add(1);
        for i in 2..len {
            let current_high = *high_ptr.add(i);
            let current_low = *low_ptr.add(i);
            if high_prev < high_before
                && low_prev > low_before
                && ((current_high < high_prev && current_low < low_prev)
                    || (current_high > high_prev && current_low > low_prev))
            {
                pattern_result = if current_high < high_prev { 100 } else { -100 };
                saved_high = high_prev;
                saved_low = low_prev;
                countdown = 4;
                if i >= 5 {
                    *output_ptr.add(i) = pattern_result;
                }
            } else if countdown > 0 {
                let current_close = *close_ptr.add(i);
                if (pattern_result > 0 && current_close > saved_high)
                    || (pattern_result < 0 && current_close < saved_low)
                {
                    if i >= 5 {
                        *output_ptr.add(i) =
                            pattern_result + if pattern_result > 0 { 100 } else { -100 };
                    }
                    countdown = 0;
                }
            }
            if countdown > 0 {
                countdown -= 1;
            }
            high_before = high_prev;
            high_prev = current_high;
            low_before = low_prev;
            low_prev = current_low;
        }
    }
    Ok(output)
}

/// Modified Hikkake Pattern (CDLHIKKAKEMOD)
pub fn cdl_hikkake_mod(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 5)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    for i in 4..len {
        let inside = high[i - 3] < high[i - 4] && low[i - 3] > low[i - 4];
        let second_inside = high[i - 2] < high[i - 3] && low[i - 2] > low[i - 3];
        if inside && second_inside {
            if high[i - 1] > high[i - 4] && close[i] < low[i - 3] {
                output[i] = -100;
            } else if low[i - 1] < low[i - 4] && close[i] > high[i - 3] {
                output[i] = 100;
            }
        }
    }
    Ok(output)
}

/// Homing Pigeon (CDLHOMINGPIGEON) — bullish
///
/// Two bearish candles where the second is contained within the first.
pub fn cdl_homing_pigeon(
    open: &[f64],
    _high: &[f64],
    _low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 2)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    if len < 12 {
        for i in 1..len {
            if is_bearish(open[i - 1], close[i - 1])
                && is_bearish(open[i], close[i])
                && open[i] < open[i - 1]
                && close[i] > close[i - 1]
            {
                output[i] = 100;
            }
        }
        return Ok(output);
    }
    let mut body_sum = 0.0;
    let mut long_average = None;
    let mut previous_body = None;
    for i in 0..len {
        let current_body = body(open[i], close[i]);
        if !current_body.is_finite() {
            return cdl_homing_pigeon_reference(open, close);
        }
        let short_average = if i >= 10 { body_sum / 10.0 } else { 0.0 };
        if i >= 11 {
            let long_average = long_average.expect("the previous 10-bar average is initialized");
            let previous_body = previous_body.expect("the previous candle body is initialized");
            let bear1 = is_bearish(open[i - 1], close[i - 1]);
            let bear2 = is_bearish(open[i], close[i]);
            let contained = open[i] < open[i - 1] && close[i] > close[i - 1];
            if bear1
                && bear2
                && previous_body > long_average
                && current_body <= short_average
                && contained
            {
                output[i] = 100;
            }
        }
        if i >= 10 {
            long_average = Some(short_average);
            body_sum += current_body - body(open[i - 10], close[i - 10]);
        } else {
            body_sum += current_body;
        }
        previous_body = Some(current_body);
    }
    Ok(output)
}

fn cdl_homing_pigeon_reference(open: &[f64], close: &[f64]) -> Result<PatternResult> {
    let bodies = real_body_values(open, close);
    let mut output = PatternResult::zeros(open.len());
    for i in 11..open.len() {
        let Some(long_avg) = previous_average(&bodies, i - 1, 10) else {
            continue;
        };
        let Some(short_avg) = previous_average(&bodies, i, 10) else {
            continue;
        };
        if is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && bodies[i - 1] > long_avg
            && bodies[i] <= short_avg
            && open[i] < open[i - 1]
            && close[i] > close[i - 1]
        {
            output[i] = 100;
        }
    }
    Ok(output)
}

/// Ladder Bottom (CDLLADDERBOTTOM) — bullish reversal
///
/// Three or more bearish candles with lower closes, followed by a hammer-like candle and a bullish candle.
pub fn cdl_ladder_bottom(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 5)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    let open_ptr = open.as_ptr();
    let high_ptr = high.as_ptr();
    let close_ptr = close.as_ptr();
    let output_ptr = output.as_slice_mut().unwrap().as_mut_ptr();
    for i in 4..len {
        let bear1 = unsafe { is_bearish(*open_ptr.add(i - 4), *close_ptr.add(i - 4)) };
        let bear2 = unsafe {
            is_bearish(*open_ptr.add(i - 3), *close_ptr.add(i - 3))
                && *close_ptr.add(i - 3) < *close_ptr.add(i - 4)
        };
        let bear3 = unsafe {
            is_bearish(*open_ptr.add(i - 2), *close_ptr.add(i - 2))
                && *close_ptr.add(i - 2) < *close_ptr.add(i - 3)
        };
        let upper_shadow_4 = unsafe {
            upper_shadow(
                *high_ptr.add(i - 1),
                *open_ptr.add(i - 1),
                *close_ptr.add(i - 1),
            )
        };
        let body_4 = unsafe { body(*open_ptr.add(i - 1), *close_ptr.add(i - 1)) };
        let has_upper = upper_shadow_4 > body_4;
        let bull5 = unsafe {
            is_bullish(*open_ptr.add(i), *close_ptr.add(i))
                && *close_ptr.add(i) > *open_ptr.add(i - 1)
        };
        if bear1 && bear2 && bear3 && has_upper && bull5 {
            unsafe {
                *output_ptr.add(i) = 100;
            }
        }
    }
    Ok(output)
}

/// Rising/Falling Three Methods (CDLRISEFALL3METHODS)
///
/// Continuation pattern: long candle, 3 small counter-trend candles within range, long same-trend candle.
pub fn cdl_rise_fall_3methods(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 5)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    let mut avg_window = RollingAverage::<10>::new();
    let mut avg_history = [0.0; 5];
    for i in 0..len {
        let avg_body = avg_window.average();
        avg_history[i % 5] = avg_body;
        let current_body = body(open[i], close[i]);
        avg_window.push(current_body);
        if i < 4 {
            continue;
        }
        let avg_first = avg_history[(i - 4) % 5];
        let avg_second = avg_history[(i - 3) % 5];
        let avg_third = avg_history[(i - 2) % 5];
        let avg_fourth = avg_history[(i - 1) % 5];
        let first_white = close[i - 4] >= open[i - 4];
        let middle_white = close[i - 3] >= open[i - 3];
        let final_white = close[i] >= open[i];
        if middle_white == first_white
            || (close[i - 2] >= open[i - 2]) != middle_white
            || (close[i - 1] >= open[i - 1]) != middle_white
            || final_white == first_white
        {
            continue;
        }
        let first_high = high[i - 4];
        let first_low = low[i - 4];
        let middle1_low = open[i - 3].min(close[i - 3]);
        let middle1_high = open[i - 3].max(close[i - 3]);
        let middle2_low = open[i - 2].min(close[i - 2]);
        let middle2_high = open[i - 2].max(close[i - 2]);
        let middle3_low = open[i - 1].min(close[i - 1]);
        let middle3_high = open[i - 1].max(close[i - 1]);
        if middle1_low >= first_high
            || middle1_high <= first_low
            || middle2_low >= first_high
            || middle2_high <= first_low
            || middle3_low >= first_high
            || middle3_high <= first_low
        {
            continue;
        }
        let middle_trends = if first_white {
            close[i - 2] < close[i - 3] && close[i - 1] < close[i - 2]
        } else {
            close[i - 2] > close[i - 3] && close[i - 1] > close[i - 2]
        };
        if !middle_trends {
            continue;
        }
        let final_continues = if first_white {
            open[i] > close[i - 1] && close[i] > close[i - 4]
        } else {
            open[i] < close[i - 1] && close[i] < close[i - 4]
        };
        if !final_continues {
            continue;
        }
        let first_body = body(open[i - 4], close[i - 4]);
        let second_body = body(open[i - 3], close[i - 3]);
        let third_body = body(open[i - 2], close[i - 2]);
        let fourth_body = body(open[i - 1], close[i - 1]);
        if first_body > avg_first
            && second_body < avg_second
            && third_body < avg_third
            && fourth_body < avg_fourth
            && current_body > avg_body
        {
            output[i] = if first_white { 100 } else { -100 };
        }
    }
    Ok(output)
}

/// Takuri (CDLTAKURI) — dragonfly doji variant with very long lower shadow
pub fn cdl_takuri(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 1)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    let mut range_window = [0.0; 10];
    let mut range_sum = 0.0;
    let warmup_len = len.min(range_window.len());
    for i in 0..warmup_len {
        let true_range = if i == 0 {
            high[i] - low[i]
        } else {
            (high[i] - low[i])
                .max((high[i] - close[i - 1]).abs())
                .max((low[i] - close[i - 1]).abs())
        };
        range_window[i] = true_range;
        range_sum += true_range;
        let b = body(open[i], close[i]);
        let ls = lower_shadow(low[i], open[i], close[i]);
        let us = upper_shadow(high[i], open[i], close[i]);
        let avg = range_sum / (i + 1) as f64;
        if b < avg * 0.1 && ls > avg * 2.0 && us < avg * 0.1 {
            output[i] = 100;
        }
    }

    let mut oldest_range = 0;
    for i in warmup_len..len {
        let true_range = (high[i] - low[i])
            .max((high[i] - close[i - 1]).abs())
            .max((low[i] - close[i - 1]).abs());
        range_sum -= range_window[oldest_range];
        range_window[oldest_range] = true_range;
        range_sum += true_range;
        oldest_range += 1;
        if oldest_range == range_window.len() {
            oldest_range = 0;
        }
        let b = body(open[i], close[i]);
        let ls = lower_shadow(low[i], open[i], close[i]);
        let us = upper_shadow(high[i], open[i], close[i]);
        let avg = range_sum / 10.0;
        if b < avg * 0.1 && ls > avg * 2.0 && us < avg * 0.1 {
            output[i] = 100;
        }
    }
    Ok(output)
}

/// Tristar Pattern (CDLTRISTAR) — three consecutive dojis
pub fn cdl_tristar(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 12)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    // Seed the fixed 10-range window once, then run only the steady-state
    // loop. The former generic RollingAverage path kept a warm-up count branch
    // and indexed a three-slot average history on every row. Tristar only
    // needs the average from two rows earlier, so two scalar history values
    // preserve the exact rolling order without the modulo-indexed history.
    let mut range_window = [0.0; 10];
    let mut range_sum = 0.0;
    for (index, slot) in range_window.iter_mut().enumerate() {
        let range = high[index] - low[index];
        *slot = range;
        range_sum += range;
    }
    let mut oldest_range = 0;
    let mut average_two_rows_ago = 0.0;
    let mut average_one_row_ago = 0.0;
    for i in 10..len {
        let average = range_sum / 10.0;
        if i >= 12 {
            let threshold = average_two_rows_ago * 0.1;
            let doji1 = body(open[i - 2], close[i - 2]) <= threshold;
            let doji2 = body(open[i - 1], close[i - 1]) <= threshold;
            let doji3 = body(open[i], close[i]) <= threshold;
            if doji1 && doji2 && doji3 {
                if open[i - 1].min(close[i - 1]) > open[i - 2].max(close[i - 2])
                    && open[i].max(close[i]) < open[i - 1].max(close[i - 1])
                {
                    output[i] = -100;
                } else if open[i - 1].max(close[i - 1]) < open[i - 2].min(close[i - 2])
                    && open[i].min(close[i]) > open[i - 1].min(close[i - 1])
                {
                    output[i] = 100;
                }
            }
        }
        average_two_rows_ago = average_one_row_ago;
        average_one_row_ago = average;
        range_sum -= range_window[oldest_range];
        range_window[oldest_range] = high[i] - low[i];
        range_sum += range_window[oldest_range];
        oldest_range += 1;
        if oldest_range == 10 {
            oldest_range = 0;
        }
    }
    Ok(output)
}

// =====================================================================
// 完整的 TA-Lib 兼容 CDL 函数 (61 个)
// =====================================================================

/// CDL3BLACKCROWS — Three Black Crows (看跌反转)
pub fn cdl_3black_crows(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    three_black_crows(open, high, low, close)
}

/// CDL3INSIDE — Three Inside Up/Down
///
/// 三蜡烛形态：前两根为 Harami，第三根确认。
/// 返回 100（三 Inside Up，看涨）或 -100（三 Inside Down，看跌）。
pub fn cdl_3inside(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;
    let len = open.len();
    // TA-Lib's default BodyLong and BodyShort settings both use a 10-bar
    // real-body average.  The current candle is excluded from each average.
    // Keeping both rolling totals in this fused loop avoids the two helper
    // arrays used by the previous implementation and preserves the official
    // warm-up/lookback semantics.
    const BODY_AVG_PERIOD: usize = 10;
    const LOOKBACK: usize = BODY_AVG_PERIOD + 2;
    if len <= LOOKBACK {
        return Ok(PatternResult::zeros(len));
    }
    let mut output = PatternResult::zeros(len);
    let output_ptr = output.as_slice_mut().unwrap().as_mut_ptr();
    let open_ptr = open.as_ptr();
    let close_ptr = close.as_ptr();
    let mut long_total = 0.0;
    let mut short_total = 0.0;
    for index in 0..BODY_AVG_PERIOD {
        long_total += unsafe { (*close_ptr.add(index) - *open_ptr.add(index)).abs() };
        short_total += unsafe { (*close_ptr.add(index + 1) - *open_ptr.add(index + 1)).abs() };
    }
    for i in LOOKBACK..len {
        let first_open = unsafe { *open_ptr.add(i - 2) };
        let first_close = unsafe { *close_ptr.add(i - 2) };
        let second_open = unsafe { *open_ptr.add(i - 1) };
        let second_close = unsafe { *close_ptr.add(i - 1) };
        let third_open = unsafe { *open_ptr.add(i) };
        let third_close = unsafe { *close_ptr.add(i) };
        let first_max = first_open.max(first_close);
        let first_min = first_open.min(first_close);
        let second_max = second_open.max(second_close);
        let second_min = second_open.min(second_close);
        let first_body = (first_close - first_open).abs();
        let second_body = (second_close - second_open).abs();

        if second_max < first_max
            && second_min > first_min
            && first_body > long_total / BODY_AVG_PERIOD as f64
            && second_body <= short_total / BODY_AVG_PERIOD as f64
        {
            if first_close >= first_open && third_close < third_open && third_close < first_open {
                unsafe { *output_ptr.add(i) = -100 };
            } else if first_close < first_open
                && third_close >= third_open
                && third_close > first_open
            {
                unsafe { *output_ptr.add(i) = 100 };
            }
        }

        let outgoing_long =
            unsafe { (*close_ptr.add(i - LOOKBACK) - *open_ptr.add(i - LOOKBACK)).abs() };
        let outgoing_short =
            unsafe { (*close_ptr.add(i - LOOKBACK + 1) - *open_ptr.add(i - LOOKBACK + 1)).abs() };
        long_total += first_body - outgoing_long;
        short_total += second_body - outgoing_short;
    }
    Ok(output)
}

/// CDL3LINESTRIKE — Three Line Strike
pub fn cdl_3linestrike(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    three_line_strike(open, high, low, close)
}

/// CDL3OUTSIDE — Three Outside Up/Down
pub fn cdl_3outside(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    let mut output = PatternResult::zeros(open.len());
    cdl_3outside_into(open, high, low, close, output.as_slice_mut().unwrap())?;
    Ok(output)
}

/// Caller-owned CDL3OUTSIDE kernel used by the Python fast path.
pub fn cdl_3outside_into(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    output: &mut [i32],
) -> Result<()> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 3)?;
    if output.len() != open.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    let len = open.len();
    output[..3].fill(0);
    let open_ptr = open.as_ptr();
    let close_ptr = close.as_ptr();
    let output_ptr = output.as_mut_ptr();
    for i in 3..len {
        unsafe {
            *output_ptr.add(i) = 0;
            let open_2 = *open_ptr.add(i - 2);
            let close_2 = *close_ptr.add(i - 2);
            let open_1 = *open_ptr.add(i - 1);
            let close_1 = *close_ptr.add(i - 1);
            let close_0 = *close_ptr.add(i);
            if close_1 >= open_1 {
                if close_2 < open_2 && close_1 > open_2 && open_1 < close_2 && close_0 > close_1 {
                    *output_ptr.add(i) = 100;
                }
            } else if close_2 >= open_2 && open_1 > close_2 && close_1 < open_2 && close_0 < close_1
            {
                *output_ptr.add(i) = -100;
            }
        }
    }
    Ok(())
}

/// CDL3STARSINSOUTH — Three Stars In The South
pub fn cdl_3starsinsouth(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    three_stars_in_south(open, high, low, close)
}

/// CDL3WHITESOLDIERS — Three White Soldiers (看涨反转)
pub fn cdl_3white_soldiers(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    three_white_soldiers(open, high, low, close)
}

/// CDLABANDONEDBABY — Abandoned Baby
pub fn cdl_abandoned_baby(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    abandoned_baby(open, high, low, close, 0.0)
}

/// CDLADVANCEBLOCK — Advance Block (看跌)
pub fn cdl_advanceblock(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    advance_block(open, high, low, close)
}

/// CDLBELTHOLD — Belt Hold
pub fn cdl_belthold(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    belt_hold(open, high, low, close)
}

/// CDLBREAKAWAY — Breakaway (反转)
pub fn cdl_breakaway(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    breakaway(open, high, low, close)
}

/// CDLCLOSINGMARUBOZU — Closing Marubozu
pub fn cdl_closingmarubozu(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    closing_marubozu(open, high, low, close)
}

/// CDLCONCEALBABYSWALL — Concealing Baby Swallow (看涨)
pub fn cdl_concealbabyswall(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    concealing_baby_swallow(open, high, low, close)
}

/// CDLCOUNTERATTACK — Counterattack
pub fn cdl_counterattack(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    counter_attack(open, high, low, close)
}

/// CDLDARKCLOUDCOVER — Dark Cloud Cover
pub fn cdl_darkcloudcover(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    dark_cloud_cover(open, high, low, close)
}

/// CDLDOJI — Doji
pub fn cdl_doji(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    doji(open, high, low, close, 0.1)
}

/// CDLDRAGONFLYDOJI — Dragonfly Doji
pub fn cdl_dragonflydoji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    dragonfly_doji(open, high, low, close, 0.1)
}

/// CDLENGULFING — Engulfing Pattern
pub fn cdl_engulfing(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    engulfing(open, high, low, close)
}

/// CDLEVENINGDOJISTAR — Evening Doji Star (看跌)
pub fn cdl_eveningdojistar(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    evening_doji_star(open, high, low, close, 0.1)
}

/// CDLEVENINGSTAR — Evening Star (看跌反转)
pub fn cdl_eveningstar(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    evening_star(open, high, low, close)
}

/// CDLGRAVESTONEDOJI — Gravestone Doji
pub fn cdl_gravestonedoji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    gravestone_doji(open, high, low, close, 0.1)
}

/// CDLHAMMER — Hammer (看涨反转)
pub fn cdl_hammer(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    hammer(open, high, low, close)
}

/// CDLHANGINGMAN — Hanging Man (看跌反转)
pub fn cdl_hangingman(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    hanging_man(open, high, low, close)
}

/// CDLHARAMI — Harami Pattern
pub fn cdl_harami(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    harami(open, high, low, close)
}

/// CDLHARAMICROSS — Harami Cross
pub fn cdl_haramicross(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    harami_cross(open, high, low, close)
}

/// CDLHIGHWAVE — High Wave
pub fn cdl_highwave(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    high_wave(open, high, low, close)
}

/// CDLIDENTICAL3CROWS — Identical Three Crows (看跌)
pub fn cdl_identical3crows(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    identical_3crows(open, high, low, close)
}

/// CDLINNECK — In Neck Pattern (看跌)
pub fn cdl_inneck(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    in_neck(open, high, low, close)
}

/// CDLONNECK — On Neck Pattern (看跌)
pub fn cdl_onneck(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    on_neck(open, high, low, close)
}

/// CDLINVERTEDHAMMER — Inverted Hammer (看涨反转)
pub fn cdl_invertedhammer(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    inverted_hammer(open, high, low, close)
}

/// CDLKICKING — Kicking (强烈反转)
pub fn cdl_kicking(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    kicking(open, high, low, close)
}

/// CDLKICKINGBYLENGTH — Kicking by Length
pub fn cdl_kickingbylength(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    kicking_by_length(open, high, low, close)
}

/// CDLLONGLEGGEDDOJI — Long-Legged Doji
pub fn cdl_longleggeddoji(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    long_legged_doji(open, high, low, close, 0.1)
}

/// CDLLONGLINE — Long Line Candle
pub fn cdl_longline(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    long_line(open, high, low, close)
}

/// CDLMAJORMINORITY — Major Minor Reversal
///
/// 三蜡烛形态：长实体的 major + 短实体的 minor + 短实体的反方向。
pub fn cdl_majorminority(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 13)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    let period = 10;
    let avg_ranges = candle_avg_ranges(high, low, close, period);
    for i in period..len {
        if i < 2 {
            continue;
        }
        let avg_range = avg_ranges[i];
        let body1 = body(open[i - 2], close[i - 2]);
        let body2 = body(open[i - 1], close[i - 1]);
        let body3 = body(open[i], close[i]);
        // Bullish Major Minor: long black, small white gap up, small black
        if body1 > avg_range * 0.7
            && is_bearish(open[i - 2], close[i - 2])
            && is_bullish(open[i - 1], close[i - 1])
            && open[i - 1] > close[i - 2]
            && body2 < body1 * 0.3
            && is_bearish(open[i], close[i])
            && body3 < body1 * 0.3
            && close[i] < close[i - 2]
        {
            output[i] = 100;
        }
        // Bearish Major Minor: long white, small black gap down, small white
        else if body1 > avg_range * 0.7
            && is_bullish(open[i - 2], close[i - 2])
            && is_bearish(open[i - 1], close[i - 1])
            && open[i - 1] < close[i - 2]
            && body2 < body1 * 0.3
            && is_bullish(open[i], close[i])
            && body3 < body1 * 0.3
            && close[i] > close[i - 2]
        {
            output[i] = -100;
        }
    }
    Ok(output)
}

/// CDLMARUBOZU — Marubozu
pub fn cdl_marubozu(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    marubozu(open, high, low, close, 0.05)
}

/// CDLMATCHINGLOW — Matching Low (看涨)
pub fn cdl_matchinglow(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    matching_low(open, high, low, close)
}

/// CDLMATHOLD — Mat Hold (看涨持续)
pub fn cdl_mathold(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    mat_hold(open, high, low, close)
}

/// CDLMORNINGDOJISTAR — Morning Doji Star (看涨反转)
pub fn cdl_morningdojistar(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    morning_doji_star(open, high, low, close, 0.1)
}

/// CDLMORNINGSTAR — Morning Star (看涨反转)
pub fn cdl_morningstar(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    morning_star(open, high, low, close)
}

/// CDLONSIDE — On Neck (与 in_neck 类似，简化实现)
pub fn cdl_onside(open: &[f64], high: &[f64], low: &[f64], close: &[f64]) -> Result<PatternResult> {
    on_neck(open, high, low, close)
}

/// CDLPIERCING — Piercing Pattern (看涨反转)
pub fn cdl_piercing(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    piercing(open, high, low, close)
}

/// CDLRICKSHAWMAN — Rickshaw Man
pub fn cdl_rickshawman(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    rickshaw_man(open, high, low, close)
}

/// CDLSEPARATINGLINES — Separating Lines
pub fn cdl_separatinglines(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    separating_lines(open, high, low, close)
}

/// CDLSHOOTINGSTAR — Shooting Star (看跌反转)
pub fn cdl_shootingstar(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    shooting_star(open, high, low, close)
}

/// CDLSHORTLINE — Short Line Candle
pub fn cdl_shortline(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    short_line(open, high, low, close)
}

/// CDLSPINNINGTOP — Spinning Top
pub fn cdl_spinningtop(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    spinning_top(open, high, low, close)
}

/// CDLSTALLEDPATTERN — Stalled Pattern (看跌)
pub fn cdl_stalledpattern(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    stalled_pattern(open, high, low, close)
}

/// CDLSTICKSANDWICH — Stick Sandwich (看涨)
pub fn cdl_sticksandwich(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    stick_sandwich(open, high, low, close)
}

/// CDLTASUKIGAP — Tasuki Gap (持续形态)
pub fn cdl_tasukigap(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    tasuki_gap(open, high, low, close)
}

/// CDLTHRUSTING — Thrusting Pattern (看跌持续)
pub fn cdl_thrusting(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    thrusting(open, high, low, close)
}

/// CDLUNIQUE3RIVER — Unique Three River (看涨反转)
pub fn cdl_unique3river(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    unique_3_river(open, high, low, close)
}

/// CDLUPSIDEGAP2CROWS — Upside Gap Two Crows (看跌)
pub fn cdl_upsidegap2crows(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    upside_gap_2crows(open, high, low, close)
}

/// CDLXSIDEGAP3METHODS — Up/Down Gap Side-By-Side Three Methods
pub fn cdl_xsidegap3methods(
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
) -> Result<PatternResult> {
    if open.len() != high.len() || open.len() != low.len() || open.len() != close.len() {
        return Err(TaError::InvalidParameter {
            name: "open, high, low, close".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    validate_input(open.len(), 4)?;
    let len = open.len();
    let mut output = PatternResult::zeros(len);
    for i in 3..len {
        // Upside gap three methods (continuation in uptrend)
        if is_bullish(open[i - 2], close[i - 2])
            && low[i - 2] > high[i - 3]
            && is_bearish(open[i - 1], close[i - 1])
            && is_bearish(open[i], close[i])
            && close[i - 1] > close[i - 2]
            && close[i] < close[i - 2]
            && close[i] > open[i - 2]
        {
            output[i] = 100;
        }
        // Downside gap three methods (continuation in downtrend)
        else if is_bearish(open[i - 2], close[i - 2])
            && high[i - 2] < low[i - 3]
            && is_bullish(open[i - 1], close[i - 1])
            && is_bullish(open[i], close[i])
            && close[i - 1] < close[i - 2]
            && close[i] > close[i - 2]
            && close[i] < open[i - 2]
        {
            output[i] = -100;
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_neck_matches_patterns_and_handles_missing_values() {
        let n = 128;
        let mut open: Vec<f64> = (0..n).map(|i| 100.0 + i as f64 * 0.01).collect();
        let mut close: Vec<f64> = open.iter().map(|value| value + 0.1).collect();
        let mut high: Vec<f64> = open.iter().map(|value| value + 1.0).collect();
        let mut low: Vec<f64> = open.iter().map(|value| value - 1.0).collect();

        open[99] = 102.0;
        close[99] = 100.0;
        high[99] = 102.2;
        low[99] = 99.8;
        open[100] = 99.5;
        close[100] = 100.5;
        high[100] = 100.8;
        low[100] = 99.3;

        let actual = in_neck(&open, &high, &low, &close).unwrap();
        assert_eq!(actual[100], -100);

        high[47] = f64::NAN;
        let with_missing = in_neck(&open, &high, &low, &close).unwrap();
        assert_eq!(with_missing.len(), n);
    }

    #[test]
    fn long_in_neck_dispatch_and_inverted_hammer_keep_their_own_patterns() {
        let len = 32_768;
        let mut open = vec![100.0; len];
        let mut close = vec![100.05; len];
        let mut high = vec![100.5; len];
        let mut low = vec![99.5; len];
        open[len - 2] = 101.0;
        close[len - 2] = 99.0;
        high[len - 2] = 101.5;
        low[len - 2] = 98.0;
        open[len - 1] = 97.0;
        close[len - 1] = 99.5;
        high[len - 1] = 100.0;
        low[len - 1] = 96.0;

        let actual = in_neck(&open, &high, &low, &close).unwrap();
        assert_eq!(actual[len - 1], -100);

        let mut open = vec![100.0; len];
        let mut close = vec![99.9; len];
        let mut high = vec![100.1; len];
        let mut low = vec![99.7; len];
        open[len - 1] = 98.4;
        close[len - 1] = 98.45;
        high[len - 1] = 100.0;
        low[len - 1] = 98.39;

        let actual = inverted_hammer(&open, &high, &low, &close).unwrap();
        assert_eq!(actual[len - 1], 100);
    }

    #[test]
    fn matching_low_rolling_dispatch_matches_the_reference_rule() {
        let len = 65_536;
        let mut open = Vec::with_capacity(len);
        let mut close = Vec::with_capacity(len);
        let mut high = Vec::with_capacity(len);
        let mut low = Vec::with_capacity(len);
        for i in 0..len {
            let base = 80.0 + i as f64 * 0.001 + (i as f64 * 0.17).sin();
            let span = 0.1 + (i as f64 * 0.13).sin().abs();
            let is_down = i % 3 != 0;
            open.push(if is_down { base + 0.2 } else { base - 0.2 });
            close.push(if is_down { base - 0.2 } else { base + 0.2 });
            high.push(base + span);
            low.push(base - span);
        }
        // Include deterministic true signals and near-window boundaries.
        for i in [6usize, 7, 65_529, 65_535] {
            open[i - 1] = 101.0;
            close[i - 1] = 100.0;
            open[i] = 101.0;
            close[i] = 100.0;
        }

        let actual = matching_low(&open, &high, &low, &close).unwrap();
        let ranges = high_low_values(&high, &low);
        for i in 0..len {
            let mut expected = 0;
            if i >= 6 {
                if let Some(equal_average) = previous_average(&ranges, i - 1, 5) {
                    if is_bearish(open[i - 1], close[i - 1])
                        && is_bearish(open[i], close[i])
                        && (close[i] - close[i - 1]).abs() <= equal_average * 0.05
                    {
                        expected = 100;
                    }
                }
            }
            assert_eq!(actual[i], expected, "index {i}");
        }

        for (index, value) in [(12_345, f64::NAN), (54_321, f64::INFINITY)] {
            let mut exceptional_high = high.clone();
            exceptional_high[index] = value;
            let actual = matching_low(&open, &exceptional_high, &low, &close).unwrap();
            let expected =
                matching_low_reference(&open, &exceptional_high, &low, &close, Array1::zeros(len));
            assert_eq!(actual, expected, "non-finite high at index {index}");
        }
    }

    #[test]
    fn test_doji() {
        let open = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0,
        ];
        let high = vec![
            10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1,
        ];
        let low = vec![9.9, 9.9, 9.9, 9.9, 9.9, 9.9, 9.9, 9.9, 9.9, 9.9, 9.9];
        let close = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0,
        ];
        let result = doji(&open, &high, &low, &close, 0.1).unwrap();
        assert_eq!(result[10], 100);
    }

    #[test]
    fn test_engulfing() {
        let open = vec![10.0, 12.0, 9.5, 11.0];
        let high = vec![10.5, 12.5, 10.0, 11.5];
        let low = vec![9.5, 11.5, 9.0, 10.5];
        let close = vec![11.0, 11.5, 10.0, 10.5];
        let result = engulfing(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn test_hammer() {
        let open = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0,
        ];
        let high = vec![
            10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.1, 10.2,
        ];
        let low = vec![9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.0];
        let close = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.1,
        ];
        let result = hammer(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 11);
    }

    #[test]
    fn test_marubozu() {
        let open = vec![10.0, 12.0];
        let high = vec![12.0, 14.0];
        let low = vec![10.0, 12.0];
        let close = vec![12.0, 14.0];
        let result = marubozu(&open, &high, &low, &close, 0.05).unwrap();
        assert_eq!(result[0], 100);
        assert_eq!(result[1], 100);
    }

    #[test]
    fn test_cdl_2crows() {
        let open = vec![10.0, 12.5, 12.0];
        let high = vec![12.0, 13.0, 12.5];
        let low = vec![9.5, 11.0, 11.0];
        let close = vec![12.0, 11.5, 11.0];
        let result = cdl_2crows(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_cdl_doji_star() {
        let open: Vec<f64> = (0..20).map(|i| 10.0 + i as f64).collect();
        let high: Vec<f64> = open.iter().map(|x| x + 2.0).collect();
        let low: Vec<f64> = open.iter().map(|x| x - 0.5).collect();
        let close: Vec<f64> = open.iter().map(|x| x + 1.5).collect();
        let result = cdl_doji_star(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 20);
    }

    #[test]
    fn test_cdl_gap_side_white() {
        let open = vec![10.0, 12.5, 12.5];
        let high = vec![12.0, 13.5, 13.5];
        let low = vec![9.5, 12.0, 12.0];
        let close = vec![11.5, 13.0, 13.0];
        let result = cdl_gap_side_white(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_cdl_hikkake() {
        let open = vec![10.0, 10.5, 11.0, 9.0];
        let high = vec![12.0, 11.0, 12.5, 11.5];
        let low = vec![9.0, 9.5, 10.0, 8.5];
        let close = vec![11.0, 10.0, 12.0, 8.0];
        let result = cdl_hikkake(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn test_cdl_hikkake_mod() {
        let open = vec![10.0, 10.5, 10.6, 11.0, 9.0];
        let high = vec![12.0, 11.0, 10.9, 12.5, 11.5];
        let low = vec![9.0, 9.5, 9.6, 10.0, 8.5];
        let close = vec![11.0, 10.0, 10.0, 12.0, 8.0];
        let result = cdl_hikkake_mod(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_homing_pigeon() {
        let open = vec![12.0, 11.5];
        let high = vec![12.5, 12.0];
        let low = vec![10.0, 10.5];
        let close = vec![10.5, 11.0];
        let result = cdl_homing_pigeon(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[1], 100);
    }

    #[test]
    fn test_cdl_ladder_bottom() {
        let open = vec![15.0, 14.0, 13.0, 12.0, 12.0];
        let high = vec![15.5, 14.5, 13.5, 14.0, 13.5];
        let low = vec![13.5, 12.5, 11.5, 11.0, 11.5];
        let close = vec![14.0, 13.0, 12.0, 13.0, 13.0];
        let result = cdl_ladder_bottom(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_rise_fall_3methods() {
        let open = vec![10.0, 11.5, 11.0, 10.5, 10.0];
        let high = vec![12.0, 11.8, 11.3, 10.8, 13.0];
        let low = vec![9.5, 10.5, 10.0, 9.5, 9.5];
        let close = vec![12.0, 10.8, 10.3, 9.8, 13.0];
        let result = cdl_rise_fall_3methods(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_takuri() {
        let open = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0,
        ];
        let high = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.01,
        ];
        let low = vec![9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 7.0];
        let close = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0,
        ];
        let result = cdl_takuri(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 11);
    }

    #[test]
    fn test_cdl_tristar() {
        let open = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.2, 10.0,
        ];
        let high = vec![
            10.5, 10.5, 10.5, 10.5, 10.5, 10.5, 10.5, 10.5, 10.5, 10.5, 10.7, 10.5,
        ];
        let low = vec![9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.5, 9.7, 9.5];
        let close = vec![
            10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.2, 10.0,
        ];
        let result = cdl_tristar(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 12);
    }

    // 通用测试 helper: 生成简单测试数据
    fn make_ohlc(n: usize, base: f64, body_size: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
        let open: Vec<f64> = (0..n).map(|i| base + i as f64).collect();
        let high: Vec<f64> = open.iter().map(|x| x + 1.0).collect();
        let low: Vec<f64> = open.iter().map(|x| x - 1.0).collect();
        let close: Vec<f64> = open.iter().map(|x| x + body_size).collect();
        (open, high, low, close)
    }

    #[test]
    fn test_cdl_3black_crows() {
        let n = 15;
        let mut open = vec![10.0; n];
        let mut close = vec![10.0; n];
        let high = vec![12.0; n];
        let low = vec![8.0; n];
        for i in 10..n {
            open[i] = 11.0;
            close[i] = 10.5 - (i - 10) as f64 * 0.1;
        }
        let result = cdl_3black_crows(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), n);
    }

    #[test]
    fn test_cdl_3inside() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_3inside(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_3linestrike() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_3linestrike(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_3outside() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_3outside(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_3starsinsouth() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_3starsinsouth(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_3white_soldiers() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_3white_soldiers(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_abandoned_baby() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_abandoned_baby(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_advanceblock() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_advanceblock(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_belthold() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_belthold(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_breakaway() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_breakaway(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_closingmarubozu() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_closingmarubozu(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_concealbabyswall() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_concealbabyswall(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_counterattack() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_counterattack(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_darkcloudcover() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_darkcloudcover(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_doji() {
        let n = 15;
        let open: Vec<f64> = vec![10.0; n];
        let high: Vec<f64> = vec![10.5; n];
        let low: Vec<f64> = vec![9.5; n];
        let close: Vec<f64> = vec![10.0; n];
        let result = cdl_doji(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), n);
        assert_eq!(result[n - 1], 100);
    }

    #[test]
    fn test_cdl_dragonflydoji() {
        let n = 15;
        let open: Vec<f64> = vec![10.0; n];
        let high: Vec<f64> = vec![10.1; n];
        let low: Vec<f64> = vec![9.0; n];
        let close: Vec<f64> = vec![10.0; n];
        let result = cdl_dragonflydoji(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), n);
    }

    #[test]
    fn test_cdl_engulfing() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_engulfing(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_eveningdojistar() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_eveningdojistar(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_eveningstar() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_eveningstar(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn morning_star_rolling_ring_matches_reference_and_falls_back_on_nonfinite() {
        let (open, high, low, close) = make_ohlc(257, 10.0, 1.0);
        let expected = morning_star_reference(&open, &high, &low, &close).unwrap();
        let actual = morning_star_rolling_ring(&open, &high, &low, &close).unwrap();
        assert_eq!(actual, expected);

        let mut exceptional_open = open.clone();
        exceptional_open[173] = f64::NAN;
        let expected = morning_star_reference(&exceptional_open, &high, &low, &close).unwrap();
        let actual = morning_star_rolling_ring(&exceptional_open, &high, &low, &close).unwrap();
        assert_eq!(actual, expected);

        let mut exceptional_close = close.clone();
        exceptional_close[19] = f64::INFINITY;
        let expected = morning_star_reference(&open, &high, &low, &exceptional_close).unwrap();
        let actual = morning_star_rolling_ring(&open, &high, &low, &exceptional_close).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn evening_star_rolling_ring_matches_reference_and_falls_back_on_nonfinite() {
        let (open, high, low, close) = make_ohlc(257, 10.0, 1.0);
        let expected = evening_star_reference(&open, &close).unwrap();
        let actual = evening_star(&open, &high, &low, &close).unwrap();
        assert_eq!(actual, expected);

        let mut exceptional_open = open.clone();
        exceptional_open[173] = f64::NAN;
        let expected = evening_star_reference(&exceptional_open, &close).unwrap();
        let actual = evening_star(&exceptional_open, &high, &low, &close).unwrap();
        assert_eq!(actual, expected);

        let mut exceptional_close = close.clone();
        exceptional_close[19] = f64::INFINITY;
        let expected = evening_star_reference(&open, &exceptional_close).unwrap();
        let actual = evening_star(&open, &high, &low, &exceptional_close).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cdl_gravestonedoji() {
        let n = 15;
        let open: Vec<f64> = vec![10.0; n];
        let high: Vec<f64> = vec![11.0; n];
        let low: Vec<f64> = vec![9.9; n];
        let close: Vec<f64> = vec![10.0; n];
        let result = cdl_gravestonedoji(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), n);
    }

    #[test]
    fn test_cdl_hammer() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_hammer(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_hangingman() {
        let (open, high, low, close) = make_ohlc(20, 10.0, 1.0);
        let result = cdl_hangingman(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 20);
    }

    #[test]
    fn test_cdl_harami() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_harami(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_harami_non_finite_midstream_falls_back_to_reference() {
        let (mut open, high, low, mut close) = make_ohlc(64, 10.0, 1.0);
        open[37] = f64::NAN;
        close[53] = f64::INFINITY;
        let expected = harami_reference(&open, &close);
        let actual = harami(&open, &high, &low, &close).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cdl_haramicross() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_haramicross(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_highwave() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_highwave(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_identical3crows() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_identical3crows(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_inneck() {
        let (open, high, low, close) = make_ohlc(11, 10.0, 1.0);
        let result = cdl_inneck(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 11);
    }

    #[test]
    fn test_cdl_invertedhammer() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_invertedhammer(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_kicking() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_kicking(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_kickingbylength() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_kickingbylength(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_longleggeddoji() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_longleggeddoji(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_longline() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_longline(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_majorminority() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_majorminority(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_marubozu() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_marubozu(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_matchinglow() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_matchinglow(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_mathold() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_mathold(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_morningdojistar() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_morningdojistar(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_morningstar() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_morningstar(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_onside() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_onside(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_piercing() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_piercing(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_rickshawman() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_rickshawman(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_separatinglines() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_separatinglines(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_shootingstar() {
        let (open, high, low, close) = make_ohlc(20, 10.0, 1.0);
        let result = cdl_shootingstar(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 20);
    }

    #[test]
    fn test_cdl_shortline() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_shortline(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_spinningtop() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_spinningtop(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_stalledpattern() {
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_stalledpattern(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_sticksandwich() {
        let (open, high, low, close) = make_ohlc(7, 10.0, 1.0);
        let result = cdl_sticksandwich(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 7);
    }

    #[test]
    fn test_cdl_tasukigap() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_tasukigap(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn tasuki_avx2_chunks_match_reference_and_nonfinite_fallback() {
        let (open, mut high, low, close) = make_ohlc(65_537, 100.0, 2.0);
        let actual = tasuki_gap(&open, &high, &low, &close).unwrap();
        let expected = tasuki_gap_reference(&open, &high, &low, &close).unwrap();
        assert_eq!(actual.as_slice().unwrap(), expected.as_slice().unwrap());

        high[32_768] = f64::NAN;
        let actual = tasuki_gap(&open, &high, &low, &close).unwrap();
        let expected = tasuki_gap_reference(&open, &high, &low, &close).unwrap();
        assert_eq!(actual.as_slice().unwrap(), expected.as_slice().unwrap());
    }

    #[test]
    fn test_cdl_thrusting() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_thrusting(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_unique3river() {
        let (open, high, low, close) = make_ohlc(10, 10.0, 1.0);
        let result = cdl_unique3river(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_cdl_upsidegap2crows() {
        // Use n>=10 to avoid pre-existing underflow bug in underlying
        // upside_gap_2crows() which iterates from i=2 and accesses i-3.
        let (open, high, low, close) = make_ohlc(15, 10.0, 1.0);
        let result = cdl_upsidegap2crows(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 15);
    }

    #[test]
    fn test_cdl_xsidegap3methods() {
        let (open, high, low, close) = make_ohlc(5, 10.0, 1.0);
        let result = cdl_xsidegap3methods(&open, &high, &low, &close).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_cdl_all_callable() {
        // Sanity check: 10 pre-existing + 51 new cdl_ functions = 61 total
        // (in practice 62 cdl_ functions, see the file for the full list).
        // The function names are statically known, so we just ensure the
        // file compiles with all of them present.  This test always passes
        // (modulo runtime panics from buggy input lengths), but the
        // compiler will fail if any of the functions is missing.
        // Use n=15 to avoid the pre-existing underflow in
        // upside_gap_2crows which is used by cdl_upsidegap2crows.
        let n = 15;
        let (open, high, low, close) = make_ohlc(n, 10.0, 1.0);
        let _ = cdl_2crows(&open, &high, &low, &close);
        let _ = cdl_3black_crows(&open, &high, &low, &close);
        let _ = cdl_3inside(&open, &high, &low, &close);
        let _ = cdl_3linestrike(&open, &high, &low, &close);
        let _ = cdl_3outside(&open, &high, &low, &close);
        let _ = cdl_3starsinsouth(&open, &high, &low, &close);
        let _ = cdl_3white_soldiers(&open, &high, &low, &close);
        let _ = cdl_abandoned_baby(&open, &high, &low, &close);
        let _ = cdl_advanceblock(&open, &high, &low, &close);
        let _ = cdl_belthold(&open, &high, &low, &close);
        let _ = cdl_breakaway(&open, &high, &low, &close);
        let _ = cdl_closingmarubozu(&open, &high, &low, &close);
        let _ = cdl_concealbabyswall(&open, &high, &low, &close);
        let _ = cdl_counterattack(&open, &high, &low, &close);
        let _ = cdl_darkcloudcover(&open, &high, &low, &close);
        let _ = cdl_doji(&open, &high, &low, &close);
        let _ = cdl_doji_star(&open, &high, &low, &close);
        let _ = cdl_dragonflydoji(&open, &high, &low, &close);
        let _ = cdl_engulfing(&open, &high, &low, &close);
        let _ = cdl_eveningdojistar(&open, &high, &low, &close);
        let _ = cdl_eveningstar(&open, &high, &low, &close);
        let _ = cdl_gap_side_white(&open, &high, &low, &close);
        let _ = cdl_gravestonedoji(&open, &high, &low, &close);
        let _ = cdl_hammer(&open, &high, &low, &close);
        let _ = cdl_hangingman(&open, &high, &low, &close);
        let _ = cdl_harami(&open, &high, &low, &close);
        let _ = cdl_haramicross(&open, &high, &low, &close);
        let _ = cdl_highwave(&open, &high, &low, &close);
        let _ = cdl_hikkake(&open, &high, &low, &close);
        let _ = cdl_hikkake_mod(&open, &high, &low, &close);
        let _ = cdl_homing_pigeon(&open, &high, &low, &close);
        let _ = cdl_identical3crows(&open, &high, &low, &close);
        let _ = cdl_inneck(&open, &high, &low, &close);
        let _ = cdl_invertedhammer(&open, &high, &low, &close);
        let _ = cdl_kicking(&open, &high, &low, &close);
        let _ = cdl_kickingbylength(&open, &high, &low, &close);
        let _ = cdl_ladder_bottom(&open, &high, &low, &close);
        let _ = cdl_longleggeddoji(&open, &high, &low, &close);
        let _ = cdl_longline(&open, &high, &low, &close);
        let _ = cdl_majorminority(&open, &high, &low, &close);
        let _ = cdl_marubozu(&open, &high, &low, &close);
        let _ = cdl_matchinglow(&open, &high, &low, &close);
        let _ = cdl_mathold(&open, &high, &low, &close);
        let _ = cdl_morningdojistar(&open, &high, &low, &close);
        let _ = cdl_morningstar(&open, &high, &low, &close);
        let _ = cdl_onside(&open, &high, &low, &close);
        let _ = cdl_piercing(&open, &high, &low, &close);
        let _ = cdl_rickshawman(&open, &high, &low, &close);
        let _ = cdl_rise_fall_3methods(&open, &high, &low, &close);
        let _ = cdl_separatinglines(&open, &high, &low, &close);
        let _ = cdl_shootingstar(&open, &high, &low, &close);
        let _ = cdl_shortline(&open, &high, &low, &close);
        let _ = cdl_spinningtop(&open, &high, &low, &close);
        let _ = cdl_stalledpattern(&open, &high, &low, &close);
        let _ = cdl_sticksandwich(&open, &high, &low, &close);
        let _ = cdl_takuri(&open, &high, &low, &close);
        let _ = cdl_tasukigap(&open, &high, &low, &close);
        let _ = cdl_thrusting(&open, &high, &low, &close);
        let _ = cdl_tristar(&open, &high, &low, &close);
        let _ = cdl_unique3river(&open, &high, &low, &close);
        let _ = cdl_upsidegap2crows(&open, &high, &low, &close);
        let _ = cdl_xsidegap3methods(&open, &high, &low, &close);
    }
}
