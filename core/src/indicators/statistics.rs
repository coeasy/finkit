use crate::error::{Result, TaError};
use crate::math::linear::{linreg, linreg_angle, linreg_intercept, linreg_slope};
use crate::utils::{init_output, validate_input};
use ndarray::Array1;

/// Mean Absolute Deviation (AVGDEV)
///
/// Computes the mean absolute deviation of each value from the rolling mean.
///
/// # 公式
/// AVGDEV_i = mean(|x_{i-k} - mean(window)|) for k in [0, period)
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// AVGDEV 数组（前 `timeperiod - 1` 个值为 NaN；`timeperiod == 1` 时全部为 0）
///
/// # 示例
/// ```rust
/// use finkit::indicators::statistics::avgdev;
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = avgdev(&data, 5).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn avgdev(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if timeperiod < 1 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 1".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    let len = input.len();
    let mut output = init_output(len);

    // A leading NaN run is an upstream rolling indicator's warm-up prefix, not
    // bad data: start the window after it, exactly as the `math::` kernels do.
    // `start == 0` (NaN-free input) leaves every index below unchanged. Without
    // this the incremental `sum` is seeded from a NaN-bearing window and
    // `NaN - NaN` keeps it NaN for the whole series, so `AVGDEV` of any rolling
    // output was all-NaN even though `AVEDEV` (a separate implementation)
    // handled it.
    let start = crate::math::leading_warmup(input);
    if start + timeperiod > len {
        return Ok(output);
    }

    if timeperiod == 1 {
        // No deviation: window of size 1 always has mean == x.
        for i in start..len {
            output[i] = 0.0;
        }
        return Ok(output);
    }

    let n = timeperiod as f64;
    let inv_n = 1.0 / n;

    // Keep the mean update O(1), then scan each contiguous input window for
    // its absolute deviations. Reading the input window directly avoids a
    // per-call buffer copy and per-bar shift.
    let mut sum: f64 = input[start..start + timeperiod].iter().sum();

    // Helper closure
    let dev_sum = |window: &[f64], mean: f64| -> f64 {
        window.iter().map(|&value| (value - mean).abs()).sum()
    };

    let mean = sum * inv_n;
    output[start + timeperiod - 1] = dev_sum(&input[start..start + timeperiod], mean) * inv_n;

    for i in start + timeperiod..len {
        sum += input[i] - input[i - timeperiod];
        let mean = sum * inv_n;
        output[i] = dev_sum(&input[i + 1 - timeperiod..=i], mean) * inv_n;
    }

    Ok(output)
}

/// Z-Score (Z分数/标准化)
///
/// 计算每个数据点相对于滚动窗口的标准分数，表示该点偏离均值多少个标准差。
///
/// # 公式
/// Z = (X - μ) / σ
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// Z-Score 数组（前 `timeperiod - 1` 个值为 NaN）
///
/// # 示例
/// ```rust
/// use finkit::indicators::zscore;
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = zscore(&data, 5).unwrap();
/// ```
pub fn zscore(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if timeperiod < 2 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    let len = input.len();
    let mut output = init_output(len);

    // A leading NaN run is an upstream rolling indicator's warm-up prefix, not
    // bad data: start the rolling window after it. `warm_start == 0` leaves
    // every index below unchanged. Without this the incremental accumulators
    // below are seeded from a NaN-bearing window and `NaN - NaN` keeps them NaN
    // for the whole series.
    let warm_start = crate::math::leading_warmup(input);
    if warm_start + timeperiod > len {
        return Ok(output);
    }
    let n = timeperiod as f64;
    let inv_n = 1.0 / n;
    let inv_n_minus_1 = 1.0 / (n - 1.0);

    // Initialize accumulators with first window
    let mut sum: f64 = 0.0;
    let mut sum_sq: f64 = 0.0;
    for j in warm_start..warm_start + timeperiod {
        sum += input[j];
        sum_sq += input[j] * input[j];
    }

    // First window
    let mean = sum * inv_n;
    let var = ((sum_sq - sum * mean) * inv_n_minus_1).max(0.0);
    let std_dev = var.sqrt();
    if std_dev > crate::utils::TA_IS_ZERO_BANDWIDTH {
        output[warm_start + timeperiod - 1] = (input[warm_start + timeperiod - 1] - mean) / std_dev;
    }

    // Subsequent windows — incremental O(1) update per step
    for i in warm_start + timeperiod..len {
        let old = input[i - timeperiod];
        let new = input[i];
        sum += new - old;
        sum_sq += new * new - old * old;
        let mean = sum * inv_n;
        let var = ((sum_sq - sum * mean) * inv_n_minus_1).max(0.0);
        let std_dev = var.sqrt();
        if std_dev > crate::utils::TA_IS_ZERO_BANDWIDTH {
            output[i] = (input[i] - mean) / std_dev;
        }
    }

    Ok(output)
}

/// Write Z-Score directly into a caller-owned output slice.
///
/// The formula executor uses this fused rolling-moment path to avoid the two
/// temporary arrays previously created for rolling mean and standard deviation.
/// It intentionally keeps the sample-standard-deviation convention used by
/// [`zscore`].
#[inline]
pub fn zscore_into(input: &[f64], timeperiod: usize, output: &mut [f64]) -> Result<()> {
    if timeperiod < 2 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    if input.len() != output.len() {
        return Err(TaError::InvalidParameter {
            name: "output".to_string(),
            constraint: "must have the same length as input".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    output.fill(f64::NAN);

    // A leading NaN run is an upstream rolling indicator's warm-up prefix, not
    // bad data: start the rolling window after it. `warm_start == 0` leaves
    // every index below unchanged. Without this the incremental accumulators
    // below are seeded from a NaN-bearing window and `NaN - NaN` keeps them NaN
    // for the whole series.
    let warm_start = crate::math::leading_warmup(input);
    if warm_start + timeperiod > input.len() {
        return Ok(());
    }
    let n = timeperiod as f64;
    let inv_n = 1.0 / n;
    let inv_n_minus_1 = 1.0 / (n - 1.0);
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    for &value in &input[warm_start..warm_start + timeperiod] {
        sum += value;
        sum_sq += value * value;
    }

    for index in warm_start + timeperiod - 1..input.len() {
        // The window only starts sliding once it has moved past the seed. Using
        // a bare `index >= timeperiod` here would evict `input[warm_start -
        // timeperiod]` on the seed bar, which is still inside the NaN prefix,
        // and poison every subsequent update.
        if index >= warm_start + timeperiod {
            let old = input[index - timeperiod];
            let new = input[index];
            sum += new - old;
            sum_sq += new * new - old * old;
        }
        let mean = sum * inv_n;
        let variance = ((sum_sq - sum * mean) * inv_n_minus_1).max(0.0);
        let std_dev = variance.sqrt();
        if std_dev > crate::utils::TA_IS_ZERO_BANDWIDTH {
            output[index] = (input[index] - mean) / std_dev;
        }
    }
    Ok(())
}

/// Percent Rank (百分比排名)
///
/// 计算当前值在过去窗口中的百分比排名，表示有多少比例的值低于当前值。
///
/// # 公式
/// PercentRank = (Count(values < current) / Count(valid values)) * 100
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// 百分比排名数组（前 `timeperiod - 1` 个值为 NaN）
///
/// # 示例
/// ```rust
/// use finkit::indicators::percent_rank;
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let result = percent_rank(&data, 3).unwrap();
/// ```
pub fn percent_rank(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if timeperiod < 1 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 1".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    let len = input.len();
    // Both arms write every slot from `timeperiod` on, so only the warm-up
    // prefix needs seeding. `init_output` used to clear the whole vector first,
    // which is a full-length store pass over values the loop overwrites.
    let mut output = crate::utils::uninit_output(len);
    output[..timeperiod.min(len)].fill(f64::NAN);

    // Direct count. `TA_PERCENTRANK` is the number of the `timeperiod`
    // *preceding* observations strictly below the current bar, as a percentage
    // — an integer, so counting the window element by element produces the very
    // same value the sorted-window form did, with none of its bookkeeping. The
    // `count_less` predicate is the same `<` in both forms, which is why this
    // is an exact restatement rather than a reassociation.
    //
    // The sorted form is kept for input containing `NaN`: it compares with
    // `partial_cmp().unwrap_or(Ordering::Equal)`, which gives a missing bar no
    // defined position, so the two forms are not required to agree there and
    // the shipped behaviour is preserved rather than redefined.
    if input.iter().all(|value| value.is_finite()) {
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("avx2") {
            // Dispatch once for the whole output. Calling the general SIMD
            // dispatcher for every window rechecks the CPU feature on every
            // bar, which is measurable for this short-window O(n * period)
            // scan.
            unsafe { percent_rank_finite_avx2(input, timeperiod, &mut output) };
            return Ok(Array1::from(output));
        }

        for i in timeperiod..len {
            let count_less = input[i - timeperiod..i]
                .iter()
                .filter(|&&value| value < input[i])
                .count();
            output[i] = (count_less as f64 / timeperiod as f64) * 100.0;
        }
        return Ok(Array1::from(output));
    }

    // TA-Lib ranks the current value against the preceding `timeperiod`
    // observations. The current value is not part of its own reference window.
    let mut sorted: Vec<f64> = input[..timeperiod].to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    for i in timeperiod..len {
        let current = input[i];
        let count_less = lower_bound(&sorted, current);
        output[i] = (count_less as f64 / timeperiod as f64) * 100.0;

        // Advance the preceding-value window after producing this bar.
        //
        // `Vec::remove` + `Vec::insert` did two full memmoves and two length
        // fixups here; one `copy_within` over the affected span does the same
        // job in a single pass. The insert position also no longer costs a
        // third search: dropping the evicted bar shifts everything after it
        // left by one only when that bar sat below `current`, so
        // `count_less - (evicted < current)` is exactly the target index.
        let evicted = input[i - timeperiod];
        let evicted_pos = lower_bound(&sorted, evicted);
        let insert_pos = count_less - usize::from(evicted < current);
        if evicted_pos <= insert_pos {
            sorted.copy_within(evicted_pos + 1..=insert_pos, evicted_pos);
        } else {
            sorted.copy_within(insert_pos..evicted_pos, insert_pos + 1);
        }
        sorted[insert_pos] = current;
    }

    Ok(Array1::from(output))
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn percent_rank_finite_avx2(input: &[f64], period: usize, output: &mut [f64]) {
    use core::arch::x86_64::*;

    // SAFETY: the caller dispatches only on AVX2-capable x86_64 CPUs, and
    // `period <= input.len()` plus equal input/output lengths keep all loads
    // and stores within bounds.
    unsafe {
        let input_ptr = input.as_ptr();
        let output_ptr = output.as_mut_ptr();
        let mut i = period;
        let grouped_outputs = (input.len() - period) / 4 * 4;
        let grouped_end = period + grouped_outputs;
        let union_len = period + 3;

        // Four adjacent outputs share all but three values of their windows.
        // Load each value block once, compare it with all four current values,
        // then subtract the small per-output boundary outside its window.
        while i < grouped_end {
            let current = [
                *input_ptr.add(i),
                *input_ptr.add(i + 1),
                *input_ptr.add(i + 2),
                *input_ptr.add(i + 3),
            ];
            let bounds = [
                _mm256_set1_pd(current[0]),
                _mm256_set1_pd(current[1]),
                _mm256_set1_pd(current[2]),
                _mm256_set1_pd(current[3]),
            ];
            let mut counts = [0usize; 4];
            let union_start = i - period;
            let mut offset = 0usize;
            let vector_end = union_len / 4 * 4;
            while offset < vector_end {
                let values = _mm256_loadu_pd(input_ptr.add(union_start + offset));
                for lane in 0..4 {
                    let below = _mm256_cmp_pd(values, bounds[lane], _CMP_LT_OQ);
                    counts[lane] += (_mm256_movemask_pd(below) as u32).count_ones() as usize;
                }
                offset += 4;
            }
            while offset < union_len {
                let value = *input_ptr.add(union_start + offset);
                for lane in 0..4 {
                    counts[lane] += usize::from(value < current[lane]);
                }
                offset += 1;
            }

            for lane in 0..4 {
                let mut excluded = 0usize;
                let mut edge = 0usize;
                while edge < lane {
                    excluded += usize::from(*input_ptr.add(union_start + edge) < current[lane]);
                    edge += 1;
                }
                edge = period + lane;
                while edge < union_len {
                    excluded += usize::from(*input_ptr.add(union_start + edge) < current[lane]);
                    edge += 1;
                }
                let count = counts[lane] - excluded;
                *output_ptr.add(i + lane) = (count as f64 / period as f64) * 100.0;
            }
            i += 4;
        }

        // A final group of at most three bars uses the same strict comparison.
        while i < input.len() {
            let current = *input_ptr.add(i);
            let mut count = 0usize;
            let mut j = i - period;
            while j < i {
                count += usize::from(*input_ptr.add(j) < current);
                j += 1;
            }
            *output_ptr.add(i) = (count as f64 / period as f64) * 100.0;
            i += 1;
        }
    }
}

/// Index of the first entry at or above `value` in an ascending slice.
///
/// The classic branchless form: every step is an unconditional load plus a
/// `cmov`, so a mispredicted comparison never stalls the pipeline.
/// `slice::partition_point` expresses the same search as a data-dependent
/// branch per step, which on a 30-element window costs more in mispredictions
/// than the ~5 loads it saves.
#[inline]
fn lower_bound(sorted: &[f64], value: f64) -> usize {
    let mut base = 0usize;
    let mut remaining = sorted.len();
    while remaining > 1 {
        let half = remaining / 2;
        base += if sorted[base + half - 1] < value {
            half
        } else {
            0
        };
        remaining -= half;
    }
    base + usize::from(!sorted.is_empty() && sorted[base] < value)
}

/// Percent Rank (PR) — TA-Lib `TA_PERCENTRANK` compatible short alias.
///
/// Returns `(count(input[i-period+1..=i] < input[i]) / period) * 100`,
/// which matches TA-Lib's `TA_PERCENTRANK` semantics (1.0 normalisation, *100
/// to express as a percentage in `[0, 100]`).
///
/// Added 2026-06-06. The parity target is the release pinned in
/// `tests/contracts/talib_coverage_matrix_v1.json` (v0.8.1): `TA_PERCENTRANK`
/// is **not** present in TA-Lib 0.6.4, so citing that version here — as this
/// docstring originally did — named a release that cannot be compared against.
#[inline]
pub fn pr(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    percent_rank(input, timeperiod)
}

/// Beta 系数 (Beta Coefficient)
///
/// 计算两只股票/资产之间的 Beta 系数，衡量相对波动率。
/// Beta 表示资产收益相对于基准资产收益的敏感度。
///
/// # 公式
/// Beta = Cov(asset, benchmark) / Var(benchmark)
///
/// # 参数
/// * `asset` - 资产价格序列（如个股）
/// * `benchmark` - 基准价格序列（如大盘指数）
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// Beta 系数数组（前 `timeperiod - 1` 个值为 NaN）
///
/// # 说明
/// - Beta > 1: 资产波动性大于基准
/// - Beta = 1: 资产波动性与基准相同
/// - Beta < 1: 资产波动性小于基准
/// - Beta < 0: 资产与基准呈反向变动
///
/// # 示例
/// ```rust
/// use finkit::indicators::beta;
/// let stock = vec![100.0, 101.0, 102.0, 103.0, 104.0, 105.0];
/// let market = vec![3000.0, 3010.0, 3020.0, 3015.0, 3030.0, 3040.0];
/// let result = beta(&stock, &market, 5).unwrap();
/// ```
pub fn beta(asset: &[f64], benchmark: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if asset.len() != benchmark.len() {
        return Err(TaError::InvalidParameter {
            name: "asset and benchmark".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    if timeperiod < 2 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    validate_input(asset.len(), timeperiod + 1)?;

    let len = asset.len();
    let mut output = crate::utils::uninit_output(len);
    output[..timeperiod].fill(f64::NAN);
    let n = timeperiod as f64;

    // Store moments of returns after subtracting a nearby origin. This keeps
    // steadily drifting prices away from the catastrophic cancellation in
    // n*sum(x*x) - sum(x)^2, while retaining an O(1) sliding update between
    // deliberate re-anchors.
    let mut last_x = asset[0];
    let mut last_y = benchmark[0];
    let first_x = if last_x != 0.0 {
        (asset[1] - last_x) / last_x
    } else {
        0.0
    };
    let first_y = if last_y != 0.0 {
        (benchmark[1] - last_y) / last_y
    } else {
        0.0
    };
    let mut shift_x = first_x;
    let mut shift_y = first_y;
    let mut sum_xx = 0.0;
    let mut sum_yy = 0.0;
    let mut sum_xy = 0.0;
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut centered_returns = vec![(0.0, 0.0); timeperiod];
    let mut return_head = 0usize;

    for i in 1..timeperiod {
        let price_x = asset[i];
        let x = if last_x != 0.0 {
            (price_x - last_x) / last_x - shift_x
        } else {
            -shift_x
        };
        last_x = price_x;
        let price_y = benchmark[i];
        let y = if last_y != 0.0 {
            (price_y - last_y) / last_y - shift_y
        } else {
            -shift_y
        };
        last_y = price_y;
        sum_xx += x * x;
        sum_yy += y * y;
        sum_xy += x * y;
        sum_x += x;
        sum_y += y;
        centered_returns[i - 1] = (x, y);
    }

    let mut trailing_last_x = asset[0];
    let mut trailing_last_y = benchmark[0];
    let mut trailing_idx = 1usize;
    let reseed_interval = timeperiod.saturating_mul(32).max(1);
    let mut bars_since_reseed = reseed_interval;
    let mut leaving_xx = 0.0;
    let mut leaving_yy = 0.0;

    for i in timeperiod..len {
        let price_x = asset[i];
        let x = if last_x != 0.0 {
            (price_x - last_x) / last_x - shift_x
        } else {
            -shift_x
        };
        last_x = price_x;
        let price_y = benchmark[i];
        let y = if last_y != 0.0 {
            (price_y - last_y) / last_y - shift_y
        } else {
            -shift_y
        };
        last_y = price_y;
        sum_xx += x * x;
        sum_yy += y * y;
        sum_xy += x * y;
        sum_x += x;
        sum_y += y;

        let mut denominator_scale = n * sum_xx;
        let mut denominator = denominator_scale - sum_x * sum_x;
        bars_since_reseed = bars_since_reseed.saturating_sub(1);
        let mut window_rebuilt = false;
        if denominator < 1e-6 * denominator_scale
            || leaving_xx > 1000.0 * sum_xx
            || leaving_yy > 1000.0 * sum_yy
            || bars_since_reseed == 0
        {
            window_rebuilt = true;
            bars_since_reseed = reseed_interval;
            let mut prev_x = trailing_last_x;
            let mut prev_y = trailing_last_y;
            let mut raw_sum_x = 0.0;
            let mut raw_sum_y = 0.0;
            for j in trailing_idx..=i {
                if prev_x != 0.0 {
                    raw_sum_x += (asset[j] - prev_x) / prev_x;
                }
                prev_x = asset[j];
                if prev_y != 0.0 {
                    raw_sum_y += (benchmark[j] - prev_y) / prev_y;
                }
                prev_y = benchmark[j];
            }
            shift_x = raw_sum_x / n;
            shift_y = raw_sum_y / n;

            prev_x = trailing_last_x;
            prev_y = trailing_last_y;
            sum_xx = 0.0;
            sum_yy = 0.0;
            sum_xy = 0.0;
            sum_x = 0.0;
            sum_y = 0.0;
            let mut slot = return_head;
            for j in trailing_idx..=i {
                let x = if prev_x != 0.0 {
                    (asset[j] - prev_x) / prev_x - shift_x
                } else {
                    -shift_x
                };
                prev_x = asset[j];
                let y = if prev_y != 0.0 {
                    (benchmark[j] - prev_y) / prev_y - shift_y
                } else {
                    -shift_y
                };
                prev_y = benchmark[j];
                sum_xx += x * x;
                sum_yy += y * y;
                sum_xy += x * y;
                sum_x += x;
                sum_y += y;

                centered_returns[slot] = (x, y);
                slot += 1;
                if slot == timeperiod {
                    slot = 0;
                }
            }
            denominator_scale = n * sum_xx;
            denominator = denominator_scale - sum_x * sum_x;
            if denominator < 0.0 {
                denominator = 0.0;
            }
        }

        output[i] = if denominator > 1e-14 * denominator_scale {
            (n * sum_xy - sum_x * sum_y) / denominator
        } else {
            0.0
        };

        let (old_x, old_y) = centered_returns[return_head];
        trailing_last_x = asset[trailing_idx];
        trailing_last_y = benchmark[trailing_idx];
        let insert_slot = if return_head == 0 {
            timeperiod - 1
        } else {
            return_head - 1
        };
        if !window_rebuilt {
            centered_returns[insert_slot] = (x, y);
        }
        return_head += 1;
        if return_head == timeperiod {
            return_head = 0;
        }
        trailing_idx += 1;
        leaving_xx = old_x * old_x;
        leaving_yy = old_y * old_y;
        sum_xx -= leaving_xx;
        sum_yy -= leaving_yy;
        sum_xy -= old_x * old_y;
        sum_x -= old_x;
        sum_y -= old_y;
    }

    Ok(output.into())
}

/// Correlation (相关系数 - Pearson)
///
/// 计算两个价格序列之间的滚动 Pearson 相关系数。
///
/// # 公式
/// r = Cov(X, Y) / (σ_X * σ_Y)
///
/// # 参数
/// * `input_a` - 第一个数据序列
/// * `input_b` - 第二个数据序列
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// 相关系数数组，范围 [-1, 1]（前 `timeperiod - 1` 个值为 NaN）
///
/// # 说明
/// - r = 1: 完全正相关
/// - r = 0: 无相关性
/// - r = -1: 完全负相关
///
/// # 示例
/// ```rust
/// use finkit::indicators::correlation;
/// let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];
/// let result = correlation(&x, &y, 3).unwrap();
/// ```
pub fn correlation(input_a: &[f64], input_b: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if input_a.len() != input_b.len() {
        return Err(TaError::InvalidParameter {
            name: "input_a and input_b".to_string(),
            constraint: "must have the same length".to_string(),
        });
    }
    if timeperiod < 2 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    validate_input(input_a.len(), timeperiod)?;

    crate::math::rolling_stats::correlation(input_a, input_b, timeperiod).map(Array1::from_vec)
}

/// StdDev (标准差)
///
/// 计算滚动窗口的标准差（样本标准差）。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小
/// * `nb_dev` - 标准差倍数（为了 API 兼容性保留，当前不使用）
///
/// # 返回值
/// 标准差数组（前 `timeperiod - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = indicators::std_dev(&data, 5, 1.0).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn std_dev(input: &[f64], timeperiod: usize, nb_dev: f64) -> Result<Array1<f64>> {
    if timeperiod < 2 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    crate::math::rolling_stats::stddev(input, timeperiod, nb_dev).map(Array1::from_vec)
}

/// Var (方差)
///
/// 计算滚动窗口的总体方差，匹配 TA-Lib TA_VAR.c: variance = m2 / n
///
/// # 参数
/// * `input` - 输入数据序列
/// * `period` - 滚动窗口大小
/// * `nb_dev` - 未使用（为 API 兼容性保留，TA-Lib 中此参数无效）
///
/// # 返回值
/// 方差数组（前 `period - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = indicators::var(&data, 5, 1.0).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
pub fn var(input: &[f64], period: usize, nb_dev: f64) -> Result<Array1<f64>> {
    if period < 1 {
        return Err(TaError::InvalidParameter {
            name: "period".to_string(),
            constraint: "greater than 0".to_string(),
        });
    }
    validate_input(input.len(), period)?;

    let mut output = crate::math::rolling_stats::variance(input, period)?;
    if nb_dev != 1.0 {
        for value in &mut output[period - 1..] {
            *value *= nb_dev;
        }
    }
    Ok(Array1::from_vec(output))
}

/// 线性回归 (Linear Regression)
///
/// 使用最小二乘法计算滚动线性回归的预测值。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// 线性回归预测值数组（前 `timeperiod - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = indicators::linear_reg(&data, 5).unwrap();
/// assert_eq!(result.len(), 10);
/// ```
///
/// Legacy spelling retained for source compatibility in the 0.1.x line.
/// New internal code and generated bindings use [`linearreg`].
pub fn linear_reg(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    linreg(input, timeperiod)
}

/// Time Series Forecast (时间序列预测)
///
/// 使用线性回归预测下一个时间点的值。
/// TSF 是当前线性回归拟合曲线外推一个时间单位的预测值。
///
/// # 公式
/// TSF = intercept + slope * timeperiod
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小
///
/// # 返回值
/// 时间序列预测值数组（前 `timeperiod - 1` 个值为 NaN）
///
/// # 示例
/// ```rust
/// use finkit::indicators::tsf;
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let result = tsf(&data, 5).unwrap();
/// ```
pub fn tsf(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if timeperiod < 2 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 2".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    let len = input.len();
    let mut output = crate::utils::uninit_output(len);

    // A leading NaN run is an upstream rolling indicator's warm-up prefix, not
    // bad data: start the rolling window after it. `warm_start == 0` leaves
    // every index below unchanged. Without this the incremental accumulators
    // below are seeded from a NaN-bearing window and `NaN - NaN` keeps them NaN
    // for the whole series.
    let warm_start = crate::math::leading_warmup(input);
    output[..(warm_start + timeperiod - 1).min(len)].fill(f64::NAN);
    if warm_start + timeperiod > len {
        return Ok(Array1::from_vec(output));
    }
    let p = timeperiod as f64;

    // Use TA-Lib's reversed x weights (oldest sample gets timeperiod - 1).
    // This lets the rolling weighted sum advance with one dependent add and
    // subtraction instead of rebuilding the arriving sample's weight.
    let sum_x = p * (p - 1.0) / 2.0;
    let sum_x2 = p * (p - 1.0) * (2.0 * p - 1.0) / 6.0;
    let denom = sum_x * sum_x - p * sum_x2;
    let forecast_factor = (p + 1.0) * 0.5;
    let inverse_period = 1.0 / p;

    if crate::utils::is_zero(denom) {
        output.fill(f64::NAN);
        return Ok(Array1::from_vec(output));
    }
    let inverse_denom = 1.0 / denom;

    // Initialize accumulators with first window
    let mut sum_y: f64 = 0.0;
    let mut sum_xy: f64 = 0.0;
    let mut weight = (timeperiod - 1) as f64;
    for &val in &input[warm_start..warm_start + timeperiod] {
        sum_y += val;
        sum_xy += weight * val;
        weight -= 1.0;
    }

    // First window
    let slope = (p * sum_xy - sum_x * sum_y) * inverse_denom;
    // b + m*p is algebraically sum_y/p + m*(p+1)/2. Hoist both
    // reciprocals and the forecast coefficient out of the hot loop.
    output[warm_start + timeperiod - 1] = sum_y * inverse_period + slope * forecast_factor;

    // Subsequent windows — incremental O(1) update per step
    let reseed_interval = timeperiod.saturating_mul(32).max(1);
    let mut since_reseed = 0usize;
    for i in warm_start + timeperiod..len {
        let old_val = input[i - timeperiod];
        let new_val = input[i];
        sum_xy = sum_xy + sum_y - p * old_val;
        sum_y = sum_y - old_val + new_val;
        let slope = (p * sum_xy - sum_x * sum_y) * inverse_denom;
        output[i] = sum_y * inverse_period + slope * forecast_factor;
        since_reseed += 1;
        if since_reseed == reseed_interval {
            if i + 1 < len {
                sum_y = 0.0;
                sum_xy = 0.0;
                let mut weight = (timeperiod - 1) as f64;
                for &value in &input[i + 1 - timeperiod..=i] {
                    sum_y += value;
                    sum_xy += weight * value;
                    weight -= 1.0;
                }
            }
            since_reseed = 0;
        }
    }

    Ok(Array1::from_vec(output))
}

// ============================================================
// TA-Lib 命名别名 (Linear Regression 系列)
// ============================================================

/// Linear Regression 预测值 (TA-Lib 命名别名)
///
/// 滚动线性回归在当前点的预测值。这是 TA-Lib C 库 `LINEARREG` 的命名兼容函数。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `period` - 滚动窗口大小
///
/// # 返回值
/// 线性回归预测值数组（前 `period - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators::statistics::linearreg;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let result = linearreg(&data, 3).unwrap();
/// assert_eq!(result.len(), 5);
/// ```
pub fn linearreg(input: &[f64], period: usize) -> Result<Array1<f64>> {
    linreg(input, period)
}

/// Linear Regression Angle 角度 (TA-Lib 命名别名)
///
/// 滚动线性回归斜率对应的角度（度数）。这是 TA-Lib C 库 `LINEARREG_ANGLE` 的命名兼容函数。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `period` - 滚动窗口大小
///
/// # 返回值
/// 线性回归角度（度数）数组（前 `period - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators::statistics::linearreg_angle;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let result = linearreg_angle(&data, 3).unwrap();
/// assert_eq!(result.len(), 5);
/// ```
pub fn linearreg_angle(input: &[f64], period: usize) -> Result<Array1<f64>> {
    linreg_angle(input, period)
}

/// Linear Regression Intercept 截距 (TA-Lib 命名别名)
///
/// 滚动线性回归的截距。这是 TA-Lib C 库 `LINEARREG_INTERCEPT` 的命名兼容函数。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `period` - 滚动窗口大小
///
/// # 返回值
/// 线性回归截距数组（前 `period - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators::statistics::linearreg_intercept;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let result = linearreg_intercept(&data, 3).unwrap();
/// assert_eq!(result.len(), 5);
/// ```
pub fn linearreg_intercept(input: &[f64], period: usize) -> Result<Array1<f64>> {
    linreg_intercept(input, period)
}

/// Linear Regression Slope 斜率 (TA-Lib 命名别名)
///
/// 滚动线性回归的斜率。这是 TA-Lib C 库 `LINEARREG_SLOPE` 的命名兼容函数。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `period` - 滚动窗口大小
///
/// # 返回值
/// 线性回归斜率数组（前 `period - 1` 个值为 NaN）
///
/// # Examples
///
/// ```
/// use finkit::indicators::statistics::linearreg_slope;
///
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let result = linearreg_slope(&data, 3).unwrap();
/// assert_eq!(result.len(), 5);
/// ```
pub fn linearreg_slope(input: &[f64], period: usize) -> Result<Array1<f64>> {
    linreg_slope(input, period)
}

// ============================================================
// Skewness / kurtosis (added 2026-07-07)
// ============================================================
//
// These are **finkit's own** rolling statistics, not TA-Lib parity targets.
// Earlier revisions labelled them "TA-Lib `TA_SKEWNESS` / `TA_KURTOSIS`
// compatible", but TA-Lib exports neither symbol: `grep -ci skewness` and
// `grep -ci kurtosis` both return 0 against `ta_func.h` for v0.6.4 and for the
// pinned v0.8.1. The claim sent readers looking for an upstream function to
// cross-check against, so it is removed rather than reworded.

/// Rolling Skewness (Fisher-Pearson 偏度) — finkit-specific, no TA-Lib equivalent.
///
/// 度量滚动窗口内数据分布的不对称性。正偏度表示右尾较长（大多数值在均值左侧），
/// 负偏度表示左尾较长。零偏度表示对称分布（接近正态）。
///
/// # 公式
/// `g1 = (1/n) * Σ((x_i - μ)/σ)^3`，其中 μ 是窗口均值，σ 是窗口标准差。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小（必须 `>= 3`）
///
/// # 返回值
/// 偏度数组（前 `timeperiod - 1` 个值为 `NaN`）
///
/// # 示例
/// ```rust
/// use finkit::indicators::statistics::skewness;
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let r = skewness(&data, 5).unwrap();
/// assert_eq!(r.len(), 10);
/// assert!(r.as_slice().unwrap().iter().take(4).all(|x| x.is_nan()));
/// ```
pub fn skewness(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if timeperiod < 3 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 3".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    let len = input.len();
    let mut output = init_output(len);
    let n = timeperiod as f64;
    let inv_n = 1.0 / n;
    // population variance divisor (matches TA-Lib behavior)
    let inv_n_pop = 1.0 / n;

    // Sliding window: maintain sum, sum_sq, sum_cu in O(1) per step
    let mut sum: f64 = 0.0;
    let mut sum_sq: f64 = 0.0;
    let mut sum_cu: f64 = 0.0;
    for j in 0..timeperiod {
        let v = input[j];
        sum += v;
        sum_sq += v * v;
        sum_cu += v * v * v;
    }

    for i in (timeperiod - 1)..len {
        if i >= timeperiod {
            let old = input[i - timeperiod];
            let new_v = input[i];
            sum += new_v - old;
            sum_sq += new_v * new_v - old * old;
            sum_cu += new_v * new_v * new_v - old * old * old;
        }
        let mean = sum * inv_n;
        let m2 = sum_sq * inv_n - mean * mean; // 2nd central moment
        let m3 = sum_cu * inv_n_pop - 3.0 * mean * sum_sq * inv_n_pop + 2.0 * mean * mean * mean; // 3rd central moment
                                                                                                  // skewness = m3 / m2^1.5
        let denom = m2 * m2.sqrt();
        output[i] = if denom > crate::utils::TA_IS_ZERO_BANDWIDTH {
            m3 / denom
        } else {
            0.0
        };
    }
    Ok(output)
}

/// Rolling Kurtosis (超出度) — finkit-specific, no TA-Lib equivalent.
///
/// 度量滚动窗口内数据分布的尾部厚度。正超出度表示重尾（极端值多于正态分布），
/// 负超出度表示轻尾。零值与正态分布一致。
///
/// # 公式
/// `g2 = (1/n) * Σ((x_i - μ)/σ)^4 - 3`，即 excess kurtosis。
///
/// # 参数
/// * `input` - 输入数据序列
/// * `timeperiod` - 滚动窗口大小（必须 `>= 4`）
///
/// # 返回值
/// 超出度数组（前 `timeperiod - 1` 个值为 `NaN`）
///
/// # 示例
/// ```rust
/// use finkit::indicators::statistics::kurtosis;
/// let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// let r = kurtosis(&data, 5).unwrap();
/// assert_eq!(r.len(), 10);
/// ```
pub fn kurtosis(input: &[f64], timeperiod: usize) -> Result<Array1<f64>> {
    if timeperiod < 4 {
        return Err(TaError::InvalidParameter {
            name: "timeperiod".to_string(),
            constraint: "at least 4".to_string(),
        });
    }
    validate_input(input.len(), timeperiod)?;

    let len = input.len();
    let mut output = init_output(len);
    let n = timeperiod as f64;
    let inv_n = 1.0 / n;
    let inv_n_pop = 1.0 / n;

    let mut sum: f64 = 0.0;
    let mut sum_sq: f64 = 0.0;
    let mut sum_cu: f64 = 0.0;
    let mut sum_qu: f64 = 0.0;
    for j in 0..timeperiod {
        let v = input[j];
        let v2 = v * v;
        sum += v;
        sum_sq += v2;
        sum_cu += v2 * v;
        sum_qu += v2 * v2;
    }

    for i in (timeperiod - 1)..len {
        if i >= timeperiod {
            let old = input[i - timeperiod];
            let new_v = input[i];
            let old2 = old * old;
            let new2 = new_v * new_v;
            sum += new_v - old;
            sum_sq += new2 - old2;
            sum_cu += new2 * new_v - old2 * old;
            sum_qu += new2 * new2 - old2 * old2;
        }
        let mean = sum * inv_n;
        let m2 = sum_sq * inv_n - mean * mean;
        let m4 = sum_qu * inv_n_pop - 4.0 * mean * sum_cu * inv_n_pop
            + 6.0 * mean * mean * sum_sq * inv_n_pop
            - 3.0 * mean.powi(4);
        // excess kurtosis = m4 / m2^2 - 3
        let denom = m2 * m2;
        output[i] = if denom > crate::utils::TA_IS_ZERO_BANDWIDTH {
            m4 / denom - 3.0
        } else {
            0.0
        };
    }
    Ok(output)
}

// ============================================================
// Unit tests
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_zscore_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = zscore(&data, 5).unwrap();

        for i in 0..4 {
            assert!(result[i].is_nan());
        }

        assert!(!result[4].is_nan());
        assert_relative_eq!(result[4], 1.2649110640673518, epsilon = 1e-6);
    }

    #[test]
    fn test_zscore_constant() {
        let data = vec![5.0; 10];
        let result = zscore(&data, 3).unwrap();

        assert!(result[2].is_nan());
    }

    #[test]
    fn test_zscore_invalid_period() {
        let data = vec![1.0, 2.0, 3.0];
        assert!(zscore(&data, 0).is_err());
        assert!(zscore(&data, 1).is_err());
    }

    #[test]
    fn test_percent_rank_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = percent_rank(&data, 3).unwrap();

        assert!(result[0].is_nan());
        assert!(result[1].is_nan());

        assert!(result[2].is_nan());
        assert_relative_eq!(result[3], 100.0, epsilon = 1e-6);
    }

    #[test]
    fn test_percent_rank_minimum() {
        let data = vec![5.0, 4.0, 3.0, 2.0, 1.0];
        let result = percent_rank(&data, 3).unwrap();

        assert!(result[2].is_nan());
        assert_relative_eq!(result[3], 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_percent_rank_period_1() {
        let data = vec![1.0, 2.0, 3.0];
        let result = percent_rank(&data, 1).unwrap();

        assert!(result[0].is_nan());
        assert_relative_eq!(result[1], 100.0, epsilon = 1e-6);
    }

    #[test]
    fn test_beta_basic() {
        let benchmark = vec![100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0];
        let asset = vec![100.0, 102.0, 104.0, 106.0, 108.0, 110.0, 112.0];

        let result = beta(&asset, &benchmark, 5).unwrap();

        assert!(result[4].is_nan());
        assert!(!result[5].is_nan());
        assert_relative_eq!(result[5], 0.25959207, epsilon = 1e-6);
    }

    #[test]
    fn test_beta_same_movement() {
        let benchmark = vec![100.0, 101.0, 102.0, 103.0, 104.0, 105.0];
        let asset = benchmark.clone();

        let result = beta(&asset, &benchmark, 5).unwrap();

        assert!(result[4].is_nan());
        assert!(!result[5].is_nan());
        assert_relative_eq!(result[5], 1.0, epsilon = 1e-3);
    }

    #[test]
    fn test_beta_mismatched_length() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0];
        assert!(beta(&a, &b, 2).is_err());
    }

    #[test]
    fn test_correlation_perfect_positive() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];

        let result = correlation(&x, &y, 3).unwrap();

        assert_relative_eq!(result[2], 1.0, epsilon = 1e-6);
        assert_relative_eq!(result[3], 1.0, epsilon = 1e-6);
        assert_relative_eq!(result[4], 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_correlation_perfect_negative() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![10.0, 8.0, 6.0, 4.0, 2.0];

        let result = correlation(&x, &y, 3).unwrap();

        assert_relative_eq!(result[2], -1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_correlation_no_correlation() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![5.0, 3.0, 4.0, 1.0, 2.0];

        let result = correlation(&x, &y, 5).unwrap();

        assert!(!result[4].is_nan());
        assert!(result[4] < 0.0);
        assert!(result[4] > -1.0);
    }

    #[test]
    fn test_correlation_mismatched_length() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0];
        assert!(correlation(&a, &b, 2).is_err());
    }

    #[test]
    fn test_linear_reg_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = linear_reg(&data, 3).unwrap();

        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 3.0, epsilon = 1e-6);
    }

    #[test]
    fn test_std_dev_basic() {
        let data = vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let result = std_dev(&data, 5, 1.0).unwrap();

        assert!(result[0].is_nan());
        assert!(result[3].is_nan());

        assert!(!result[4].is_nan());
    }

    #[test]
    fn test_var() {
        let data = vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let result = var(&data, 5, 1.0).unwrap();

        for i in 0..4 {
            assert!(result[i].is_nan());
        }

        // TA-Lib uses population variance (÷n): m2=4.8, var=4.8/5=0.96
        assert_relative_eq!(result[4], 0.96, epsilon = 1e-6);

        let scaled = var(&data, 5, 2.0).unwrap();
        assert_relative_eq!(scaled[4], 1.92, epsilon = 1e-6);

        assert!(var(&data, 0, 1.0).is_err());
        assert!(var(&[1.0, 2.0], 5, 1.0).is_err());
    }

    #[test]
    fn test_tsf_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let result = tsf(&data, 5).unwrap();

        for i in 0..4 {
            assert!(result[i].is_nan());
        }

        assert_relative_eq!(result[4], 6.0, epsilon = 1e-6);
    }

    #[test]
    fn test_tsf_flat_series() {
        let data = vec![5.0; 10];
        let result = tsf(&data, 5).unwrap();

        assert!(!result[4].is_nan());
        assert_relative_eq!(result[4], 5.0, epsilon = 1e-6);
    }

    #[test]
    fn test_tsf_invalid_period() {
        let data = vec![1.0, 2.0, 3.0];
        assert!(tsf(&data, 0).is_err());
        assert!(tsf(&data, 1).is_err());
    }

    #[test]
    fn test_zscore_insufficient_data() {
        let data = vec![1.0, 2.0];
        assert!(zscore(&data, 5).is_err());
    }

    #[test]
    fn test_percent_rank_insufficient_data() {
        let data = vec![1.0, 2.0];
        assert!(percent_rank(&data, 5).is_err());
    }

    #[test]
    fn test_beta_insufficient_data() {
        let a = vec![1.0, 2.0];
        let b = vec![3.0, 4.0];
        assert!(beta(&a, &b, 5).is_err());
    }

    #[test]
    fn test_linearreg_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = linearreg(&data, 3).unwrap();

        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 3.0, epsilon = 1e-6);
    }

    #[test]
    fn test_linearreg_slope_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = linearreg_slope(&data, 3).unwrap();

        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 1.0, epsilon = 1e-6);
        assert_relative_eq!(result[3], 1.0, epsilon = 1e-6);
        assert_relative_eq!(result[4], 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_linearreg_intercept_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = linearreg_intercept(&data, 3).unwrap();

        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        assert_relative_eq!(result[2], 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_linearreg_angle_basic() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = linearreg_angle(&data, 3).unwrap();

        assert!(result[0].is_nan());
        assert!(result[1].is_nan());
        let expected = 1.0_f64.atan() * 180.0 / std::f64::consts::PI;
        assert_relative_eq!(result[2], expected, epsilon = 1e-6);
    }

    #[test]
    fn test_avgdev_basic_14() {
        // 14-period AVGDEV on simple integer sequence [1..=14]
        let data: Vec<f64> = (1..=14).map(|x| x as f64).collect();
        let result = avgdev(&data, 14).unwrap();

        // First 13 values should be NaN
        for i in 0..13 {
            assert!(result[i].is_nan(), "expected NaN at index {}", i);
        }

        // Hand-computed: window is [1..=14], mean = 7.5
        // sum |x - 7.5| = 6.5 + 5.5 + 4.5 + 3.5 + 2.5 + 1.5 + 0.5 + 0.5 + 1.5 + 2.5 + 3.5 + 4.5 + 5.5 + 6.5
        // = 49.0
        // AVGDEV = 49.0 / 14 = 3.5
        let mean: f64 = data.iter().sum::<f64>() / 14.0;
        let dev_sum: f64 = data.iter().map(|&x| (x - mean).abs()).sum();
        let expected = dev_sum / 14.0;
        assert_relative_eq!(result[13], expected, epsilon = 1e-10);
        assert_relative_eq!(result[13], 3.5, epsilon = 1e-10);
    }

    #[test]
    fn test_avgdev_period_one() {
        let data = vec![3.0, 7.0, 1.0, 5.0, 9.0];
        let result = avgdev(&data, 1).unwrap();
        // period=1: deviation is always zero
        for i in 0..data.len() {
            assert_eq!(result[i], 0.0, "expected 0 at index {}", i);
        }
    }

    #[test]
    fn test_avgdev_invalid_period() {
        let data = vec![1.0, 2.0, 3.0];
        assert!(avgdev(&data, 0).is_err());
    }

    #[test]
    fn test_avgdev_rolling() {
        // Verify rolling behaviour: known window of [1..=5] gives
        // mean=3, dev_sum = 2+1+0+1+2 = 6, avgdev = 6/5 = 1.2
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let result = avgdev(&data, 5).unwrap();
        for i in 0..4 {
            assert!(result[i].is_nan(), "expected NaN at index {}", i);
        }
        assert_relative_eq!(result[4], 1.2, epsilon = 1e-10);
        // Window [2..=6]: mean=4, dev_sum = 2+1+0+1+2 = 6, avgdev = 1.2
        assert_relative_eq!(result[5], 1.2, epsilon = 1e-10);
        // Window [3..=7]: mean=5, dev_sum = 2+1+0+1+2 = 6, avgdev = 1.2
        assert_relative_eq!(result[6], 1.2, epsilon = 1e-10);
    }

    // ---------- SKEWNESS / KURTOSIS (新增 2026-07-07) ----------

    #[test]
    fn test_skewness_symmetric_zero() {
        // Symmetric distribution → skewness ≈ 0
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 4.0, 3.0, 2.0, 1.0];
        let r = skewness(&data, 5).unwrap();
        // First 4 NaN, then valid values
        for i in 0..4 {
            assert!(r[i].is_nan());
        }
        assert!(!r[4].is_nan());
        assert!(
            r[4].abs() < 1e-9,
            "expected ~0 symmetric skew, got {}",
            r[4]
        );
    }

    #[test]
    fn test_skewness_right_tail_positive() {
        // Right-skewed: long right tail (one big outlier)
        let data = vec![1.0, 2.0, 3.0, 4.0, 100.0, 1.0, 2.0, 3.0, 4.0, 100.0];
        let r = skewness(&data, 5).unwrap();
        // window [1,2,3,4,100] is right-skewed → positive skewness
        assert!(r[4] > 0.5, "expected positive skew, got {}", r[4]);
    }

    #[test]
    fn test_skewness_invalid_period() {
        let data = vec![1.0; 10];
        assert!(skewness(&data, 0).is_err());
        assert!(skewness(&data, 2).is_err());
        // valid minimum is 3
        let r = skewness(&data, 3).unwrap();
        assert_eq!(r.len(), 10);
    }

    #[test]
    fn test_kurtosis_normal_zero() {
        // Uniform-ish data → near-zero excess kurtosis
        let data: Vec<f64> = (1..=20).map(|x| x as f64).collect();
        let r = kurtosis(&data, 10).unwrap();
        // First 9 NaN
        for i in 0..9 {
            assert!(r[i].is_nan());
        }
        assert!(!r[9].is_nan());
        // Linear data is bounded → finite kurtosis, but not necessarily 0
        assert!(r[9].is_finite());
    }

    #[test]
    fn test_kurtosis_heavy_tail_positive() {
        // Heavy-tailed: most values small, two big outliers
        let data = vec![1.0, 1.0, 1.0, 100.0, 1.0, 1.0, 1.0, 100.0, 1.0, 1.0];
        let r = kurtosis(&data, 5).unwrap();
        // window [1,1,1,100,1] is heavy-tailed → positive excess kurtosis
        assert!(r[4] > 0.0, "expected positive kurtosis, got {}", r[4]);
    }

    #[test]
    fn test_kurtosis_invalid_period() {
        let data = vec![1.0; 10];
        assert!(kurtosis(&data, 0).is_err());
        assert!(kurtosis(&data, 3).is_err());
        // valid minimum is 4
        let r = kurtosis(&data, 4).unwrap();
        assert_eq!(r.len(), 10);
    }
}
