# Indicator Catalog

> **SSOT** — auto-generated from `core/src/indicators/mod.rs` and submodule `pub fn` exports.
> Do not edit manually. Regenerate: `python scripts/gen_ssot_docs.py --generate`

Modules exported from `indicators/mod.rs`: **36** | Public indicator functions: **394**

## astock

| Function |
|----------|
| `committee_ratio` |
| `consecutive_limit` |
| `consecutive_limit_days` |
| `cost` |
| `dragon_tiger_net_buy` |
| `limit_down` |
| `limit_up` |
| `limit_up_strength` |
| `main_net_inflow` |
| `margin_balance` |
| `margin_buy_amount` |
| `money_flow` |
| `north_bound_flow` |
| `rs_ratio` |
| `seal_amount` |
| `sector_strength` |
| `short_balance` |
| `turnover` |
| `turnover_percentile` |
| `volume_ratio` |
| `winner` |

## breadth

| Function |
|----------|
| `advance_decline_line` |
| `advance_decline_ratio` |
| `mcclellan_oscillator` |
| `mcclellan_summation` |
| `new_highs_lows` |
| `trin` |

## chart

| Function |
|----------|
| `heikin_ashi` |
| `zigzag` |

## china

| Function |
|----------|
| `ar` |
| `bias` |
| `br` |
| `cr` |
| `dma` |
| `dpo` |
| `ene` |
| `expma` |
| `kdj` |
| `psy` |
| `vr` |

## classic_patterns

| Function |
|----------|
| `darvas_box` |
| `kagi` |
| `point_and_figure` |
| `renko` |
| `three_line_break` |
| `williams_alligator` |

## classic_tools

| Function |
|----------|
| `andrews_pitchfork` |
| `gann_angles` |
| `median_price` |
| `speed_resistance_lines` |
| `weighted_close` |

## consolidation

| Function |
|----------|
| `bottom_breakout` |
| `bottom_breakout_score` |
| `consolidation_score` |
| `is_sideways` |
| `sideways_duration` |
| `sideways_quality` |
| `sideways_tilt` |
| `top_breakdown` |
| `top_breakdown_score` |

## cycle

| Function |
|----------|
| `bandpass` |
| `decycler` |
| `ehlers_ema_super_smoother` |
| `ehlers_fisher_transform` |
| `ehlers_instantaneous_trendline` |
| `ehlers_roofing_filter_v2` |
| `ehlers_sidewinder` |
| `ht_dcperiod` |
| `ht_dcperiod_into` |
| `ht_dcphase` |
| `ht_dcphase_into` |
| `ht_measurement` |
| `ht_phasor` |
| `ht_phasor_into` |
| `ht_sine` |
| `ht_sine_into` |
| `ht_trendline` |
| `ht_trendline_into` |
| `ht_trendmode` |
| `ht_trendmode_into` |
| `instantaneous_trendline` |
| `roofing_filter` |
| `super_smoother` |
| `super_smoother_3pole` |

## donchian

| Function |
|----------|
| `donchian` |

## fibonacci

| Function |
|----------|
| `fibonacci_retracement` |

## ichimoku

| Function |
|----------|
| `ichimoku` |
| `ichimoku_default` |

## math_operators

| Function |
|----------|
| `add` |
| `div` |
| `max` |
| `maxindex` |
| `min` |
| `minindex` |
| `minmax` |
| `minmaxindex` |
| `minus` |
| `mult` |
| `sub` |
| `sum` |

## math_transform

| Function |
|----------|
| `acos` |
| `asin` |
| `atan` |
| `ceil` |
| `cos` |
| `cosh` |
| `exp` |
| `floor` |
| `ln` |
| `log10` |
| `sin` |
| `sinh` |
| `sqrt` |
| `tan` |
| `tanh` |

## momentum

| Function |
|----------|
| `adx` |
| `adx_from_di_into` |
| `adx_into` |
| `adxr` |
| `adxr_into` |
| `apo` |
| `apo_with_ma_type` |
| `aroon` |
| `aroon_into` |
| `aroonosc` |
| `bop` |
| `cci` |
| `cci_into` |
| `cci_source_into` |
| `cmo` |
| `cmo_fast_into` |
| `dx` |
| `dx_into` |
| `elder_ray` |
| `macd` |
| `macd_fast_into` |
| `macd_into` |
| `macd_line_into` |
| `macdext` |
| `macdfix` |
| `macdfix_into` |
| `macdfix_with_signal` |
| `mfi` |
| `minus_di` |
| `minus_di_fast_into` |
| `minus_dm` |
| `minus_dm_with_period` |
| `mom` |
| `mom_into` |
| `plus_di` |
| `plus_di_fast_into` |
| `plus_dm` |
| `plus_dm_with_period` |
| `ppo` |
| `ppo_with_ma_type` |
| `roc` |
| `roc_into` |
| `rocp` |
| `rocr` |
| `rocr100` |
| `rsi` |
| `rsi_into` |
| `stoch` |
| `stoch_into` |
| `stoch_with_ma_types` |
| `stochf` |
| `stochf_into` |
| `stochf_with_ma_type` |
| `stochrsi` |
| `stochrsi_into` |
| `stochrsi_with_ma_type` |
| `trix` |
| `trix_into` |
| `ultosc` |
| `ultosc_into` |
| `willr` |
| `willr14_into` |
| `willr_into` |

## momentum_ext

| Function |
|----------|
| `ao` |
| `chande_forecast_oscillator` |
| `chande_kroll_stop` |
| `chop` |
| `connors_rsi` |
| `coppock` |
| `fisher` |
| `imi` |
| `inertia` |
| `kst` |
| `qstick` |
| `rvi` |
| `squeeze_momentum` |
| `stc` |
| `stoch_rsi` |
| `tsi` |
| `ttm_squeeze` |
| `vortex` |
| `williams_fractal` |

## overlap

| Function |
|----------|
| `accbands` |
| `alma` |
| `bbands` |
| `bbands_into` |
| `bbands_with_ma_type` |
| `dema_into` |
| `efficiency_ratio` |
| `frama` |
| `hma` |
| `jma` |
| `ma` |
| `mama` |
| `mama_into` |
| `mavp_with_ma_type` |
| `midpoint` |
| `midpoint14_into` |
| `midpoint_into` |
| `midprice` |
| `midprice14_into` |
| `midprice_into` |
| `sar` |
| `sar_with_factors_into` |
| `sarext` |
| `sarext_sar_into` |
| `t3` |
| `t3_into` |
| `tema_into` |
| `vidya` |

## parallel

| Function |
|----------|
| `parallel_atr_batch` |
| `parallel_ema_batch` |
| `parallel_ema_multi_period` |
| `parallel_rsi_batch` |
| `parallel_sma_batch` |
| `parallel_sma_multi_period` |
| `rayon_thread_count` |

## pivot

| Function |
|----------|
| `pivot_points` |

## price_transform

| Function |
|----------|
| `avgprice` |
| `avgprice_into` |
| `medprice` |
| `medprice_into` |
| `typprice` |
| `typprice_into` |
| `wclprice` |
| `wclprice_into` |

## relative_strength

| Function |
|----------|
| `is_strong` |
| `is_weak` |
| `relative_strength_rank` |
| `rs_momentum` |
| `rs_rating` |
| `rs_slope` |

## screening

| Function |
|----------|
| `breakout_down` |
| `breakout_up` |
| `dead_cross` |
| `gap_signal` |
| `golden_cross` |
| `ma_alignment` |
| `relative_strength` |
| `trend_breakout_signal` |
| `volume_surge` |

## sentiment

| Function |
|----------|
| `fear_greed_index` |
| `put_call_ratio` |
| `vix_like_volatility` |
| `volatility_index` |

## short_term

| Function |
|----------|
| `big_yang_count` |
| `big_yang_score` |
| `big_yin_count` |
| `big_yin_score` |
| `decline_momentum` |
| `inverted_v_reversal` |
| `inverted_v_reversal_score` |
| `limit_up_streak` |
| `rebound_momentum` |
| `strong_decline` |
| `strong_decline_score` |
| `strong_rebound` |
| `strong_rebound_score` |
| `v_shape_reversal` |
| `v_shape_reversal_score` |

## smc

| Function |
|----------|
| `break_of_structure` |
| `change_of_character` |
| `fair_value_gap` |
| `liquidity_zones` |
| `order_block` |
| `smc_signals` |

## statistics

| Function |
|----------|
| `avgdev` |
| `beta` |
| `correlation` |
| `kurtosis` |
| `linear_reg` |
| `linearreg` |
| `linearreg_angle` |
| `linearreg_intercept` |
| `linearreg_slope` |
| `percent_rank` |
| `pr` |
| `skewness` |
| `std_dev` |
| `tsf` |
| `var` |
| `zscore` |
| `zscore_into` |

## supertrend

| Function |
|----------|
| `supertrend` |
| `supertrend_default` |
| `supertrend_multi` |
| `supertrend_talib_compat` |
| `supertrend_talib_compat_i32` |
| `wow_direction` |

## sweep

| Function |
|----------|
| `ema_sweep` |
| `rsi_sweep` |
| `sma_sweep` |

## sweep_engine

| Function |
|----------|
| `new` |
| `run` |
| `sequential` |
| `values` |

## sweepable

_No `pub fn` exports in this module file._

## talib_ext

| Function |
|----------|
| `ac` |
| `adr` |
| `cmou` |
| `cvi` |
| `efi` |
| `eri` |
| `fosc` |
| `fractal` |
| `fractal_i32` |
| `kc` |
| `kdj` |
| `marketfi` |
| `massi` |
| `percentile` |
| `pvo` |
| `qstick` |
| `rma_profile` |
| `rma_profile_into` |
| `rolling_minmax` |
| `rvi_profile` |
| `rvol` |
| `smi` |
| `vhf` |
| `wad` |

## top_bottom

| Function |
|----------|
| `local_extremum` |
| `swing_high_low` |
| `trend_reversal_confirm` |

## volatility

| Function |
|----------|
| `atr` |
| `atr_into` |
| `natr` |
| `natr_into` |
| `trange` |
| `trange_dzh_into` |
| `trange_into` |

## volatility_ext

| Function |
|----------|
| `adr` |
| `atr_trailing_stop` |
| `calmar_ratio` |
| `chaikin_volatility` |
| `chandelier_exit` |
| `choppiness_index` |
| `garman_klass_volatility` |
| `historical_volatility` |
| `information_ratio` |
| `keltner` |
| `keltner_channel` |
| `keltner_channel_ext` |
| `mass_index` |
| `max_drawdown` |
| `parkinson_volatility` |
| `realized_volatility` |
| `rogers_satchell_volatility` |
| `semivariance` |
| `sortino_ratio` |
| `ulcer_index` |
| `yang_zhang_volatility` |

## volume

| Function |
|----------|
| `ad` |
| `ad_into` |
| `adosc` |
| `adosc_into` |
| `anchored_vwap` |
| `obv` |
| `obv_into` |
| `volume_profile` |
| `vwap` |
| `vwap_bands` |
| `vwap_mtf` |

## volume_ext

| Function |
|----------|
| `cmf` |
| `eom` |
| `force_index` |
| `kvo` |
| `mfi_ext` |
| `nvi` |
| `pvi` |
| `pvt` |
| `twiggs_money_flow` |
| `volume_momentum` |
| `volume_oscillator` |
| `volume_roc` |
| `vwmacd` |
| `vzo` |

## volume_profile

| Function |
|----------|
| `market_profile_tpo` |
| `volume_nodes` |
| `vwap_anchored_session` |

## Regenerate

```bash
python scripts/gen_ssot_docs.py --generate
python scripts/gen_ssot_docs.py --check   # CI gate
```
