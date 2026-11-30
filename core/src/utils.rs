use ndarray::Array1;

/// Calculate the True Range of a single period
///
/// # Arguments
/// * `high` - Current high price
/// * `low` - Current low price
/// * `prev_close` - Previous close price
///
/// # Returns
/// The true range value
///
/// # NaN semantics (canonical)
///
/// `f64::max` ignores NaN operands, so a NaN in the OHLC inputs is *absorbed*
/// as long as the other two candidates are finite — the TA-Lib behaviour
/// (`ta_utility.h` computes true range with nested `fmax`, and C `fmax`
/// discards NaN). This is the **one** canonical true-range semantics: every
/// ADX/ATR/TRANGE-family kernel routes through here (or the bit-identical
/// `math::kernels::volatility::true_range`), and comparison-style rewrites
/// (`if x > range { range = x }`, which *propagate* NaN) are forbidden — they
/// made ADX and ATR disagree on the same NaN OHLC (V5 R1-1).
#[inline]
pub fn true_range(high: f64, low: f64, prev_close: f64) -> f64 {
    (high - low)
        .max((high - prev_close).abs())
        .max((low - prev_close).abs())
}

/// The zero-comparison policy points for the TA-Lib indicator surface.
///
/// Many TA-Lib kernels use `TA_IS_ZERO(v)`, the epsilon comparison around
/// zero represented by [`TA_IS_ZERO_BANDWIDTH`] and [`is_zero`]. A few
/// indicators have a narrower function-specific contract: NATR is scale-free
/// and TA-Lib v0.8.1 checks its close divisor for exact zero only, so it uses
/// [`is_exact_zero`]. Use the predicate documented by the corresponding
/// reference implementation instead of inventing a tolerance: Finkit
/// historically used `1e-15` where TA-Lib used the wider band, causing parity
/// failures on values no golden corpus covered (V5 R1-2).
///
/// **Scope: `core/src/indicators/**`, `core/src/streaming/**` and
/// `core/src/math/kernels/**` only** — the code whose output is contractually
/// "the same number TA-Lib prints". Each kernel follows its own TA-Lib zero
/// contract; most use this band, while NATR uses exact zero. The fallback
/// value must also match the reference (e.g. ADX family: DI and DX fall back
/// to `0.0`, STOCH falls back to `50.0`).
///
/// The formula language runtime and the finkit-specific analytics deliberately
/// do **not** use this band; see [`NUMERIC_EPSILON`] for why, and
/// `scripts/check_zero_guard_policy.py` for the gate that keeps the tolerances
/// from being spelled out inline again.
#[inline]
pub fn is_zero(value: f64) -> bool {
    value > -crate::utils::TA_IS_ZERO_BANDWIDTH && value < crate::utils::TA_IS_ZERO_BANDWIDTH
}

/// Exact zero test for TA-Lib functions whose divisor is scale-free.
///
/// NATR uses this contract so instruments quoted below the general
/// `TA_IS_ZERO_BANDWIDTH` are still normalized by their non-zero close.
#[inline]
pub fn is_exact_zero(value: f64) -> bool {
    value == 0.0
}

/// The band width behind [`is_zero`], kept as a named constant so the policy
/// is greppable and a future re-alignment has exactly one place to change.
pub const TA_IS_ZERO_BANDWIDTH: f64 = 1e-8;

/// The near-zero band for the **formula-language runtime and finkit-specific
/// analytics** — deliberately *not* [`TA_IS_ZERO_BANDWIDTH`].
///
/// Widening these guards to TA-Lib's 1e-8 is not a parity fix, it is a
/// behaviour change with no parity claim behind it, and it destroys documented
/// contracts. The Alpha158 factor library is the proof: its expressions
/// regularise denominators with Qlib's `+1e-12` idiom, so a *normal*
/// denominator sits at ~1e-12. Under a 1e-8 band every such divisor is judged
/// zero and the factor returns `NaN`. `core/tests/alpha158_parity.rs`
/// (`the_division_guard_explains_the_wvma_family`) pins that mechanism, and it
/// failed the moment the band was widened — the golden corpus earning its keep.
///
/// So the two bands are a *contract distinction*, not an inconsistency:
///
/// | surface | band | whose number is it |
/// | --- | --- | --- |
/// | indicators / streaming / math kernels | per-function TA-Lib contract; generally [`TA_IS_ZERO_BANDWIDTH`] (1e-8), exact zero for NATR | TA-Lib's |
/// | formula runtime / features / transforms / risk | [`NUMERIC_EPSILON`] (1e-15) | finkit's own |
///
/// Both are named, both are gated; neither is written inline.
pub const NUMERIC_EPSILON: f64 = 1e-15;

/// Validate that input data is not empty
///
/// # Arguments
/// * `len` - Length of input data
/// * `required` - Minimum required length
///
/// # Returns
/// Result indicating whether the input is valid
pub fn validate_input(len: usize, required: usize) -> crate::error::Result<()> {
    if len == 0 {
        return Err(crate::error::TaError::EmptyInput);
    }
    if len < required {
        return Err(crate::error::TaError::InsufficientData {
            length: len,
            required,
        });
    }
    Ok(())
}

/// Validate that a parameter value meets a constraint
///
/// # Arguments
/// * `name` - Parameter name
/// * `value` - Parameter value
/// * `constraint` - Constraint description
/// * `valid` - Whether the constraint is satisfied
///
/// # Returns
/// Result indicating whether the parameter is valid
#[inline]
pub fn validate_param<F: FnOnce() -> bool>(
    name: &str,
    constraint: &str,
    valid: F,
) -> crate::error::Result<()> {
    if !valid() {
        return Err(crate::error::TaError::InvalidParameter {
            name: name.to_string(),
            constraint: constraint.to_string(),
        });
    }
    Ok(())
}

/// Calculate exponential smoothing factor
///
/// # Arguments
/// * `period` - The lookback period
///
/// # Returns
/// The smoothing factor (2.0 / (period + 1.0))
#[inline]
pub fn smoothing_factor(period: usize) -> f64 {
    2.0 / (period as f64 + 1.0)
}

/// Initialize output array with NaN values
///
/// # Arguments
/// * `len` - Length of the output array
///
/// # Returns
/// Array1 filled with NaN values
#[inline]
pub fn init_output(len: usize) -> Array1<f64> {
    // Pre-allocate with zeros, then SIMD-fill with NaN for 4-8x speedup
    // over Array1::from_elem (which uses a generic iterator-fill path).
    let mut arr = Array1::<f64>::zeros(len);
    simd_fill_nan(arr.as_slice_mut().expect("Array1 is contiguous"));
    arr
}

/// Allocate an output buffer of `len` uninitialized `f64` values.
///
/// **Contract: the caller must write every slot before reading it.**
///
/// The kernel conventions in this crate make that the normal case. A rolling
/// kernel writes `lookback..len` and seeds `..lookback` itself, so allocating
/// with `vec![f64::NAN; len]` only to have the kernel overwrite it adds a
/// full-length store pass for nothing — 8 MB per buffer on a million-bar series,
/// which on `BBANDS` (three buffers) was ~19% of the whole call.
///
/// Use [`init_output`] instead when the buffer may be read before it is fully
/// written (an early-return path that leaves part of it untouched).
///
/// Kept as `expect` (not `allow`): CI denies unfulfilled lint expectations, so
/// the annotation fails the build if the `set_len` it grants ever goes away.
#[inline]
#[expect(clippy::uninit_vec)]
pub(crate) fn uninit_output(len: usize) -> Vec<f64> {
    let mut output = Vec::with_capacity(len);
    // SAFETY: `with_capacity` has just reserved at least `len` slots, so
    // `set_len(len)` stays inside the allocation. `f64` has no drop glue and no
    // invalid bit patterns, so the uninitialized elements are well-defined (if
    // unspecified) values. Whether they are ever read is the caller's contract,
    // stated above.
    unsafe { output.set_len(len) };
    output
}

/// Allocate an output buffer of `len` uninitialized `i32` values.
///
/// **Contract: the caller must write every slot before reading it.**
#[inline]
#[expect(clippy::uninit_vec)]
pub(crate) fn uninit_output_i32(len: usize) -> Vec<i32> {
    let mut output = Vec::with_capacity(len);
    // SAFETY: the allocation has capacity for `len` elements, and every i32 bit
    // pattern is valid. Callers must initialize every slot before reading.
    unsafe { output.set_len(len) };
    output
}

/// SIMD-accelerated NaN fill: writes `f64::NAN` to every element of `buf`.
///
/// On x86_64 with AVX2, fills 4 f64s per iteration. Falls back to a scalar
/// memset otherwise. This avoids the generic iterator-fill path in
/// `Array1::from_elem`, which is ~8x slower for large arrays.
#[inline]
pub fn simd_fill_nan(buf: &mut [f64]) {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        if is_x86_feature_detected!("avx2") {
            unsafe { fill_nan_avx2(buf) };
            return;
        }
    }
    fill_nan_scalar(buf);
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn fill_nan_avx2(buf: &mut [f64]) {
    use std::arch::x86_64::*;
    // f64::NAN as a __m256d — high bit set, exponent all-ones, mantissa non-zero
    let nan_bits = f64::NAN.to_bits();
    let nan_vec = _mm256_set1_pd(f64::from_bits(nan_bits));
    let len = buf.len();
    let ptr = buf.as_mut_ptr();
    let chunks = len / 4;
    for i in 0..chunks {
        unsafe {
            let p = ptr.add(i * 4);
            _mm256_storeu_pd(p, nan_vec);
        }
    }
    // Tail
    let tail_start = chunks * 4;
    for i in tail_start..len {
        unsafe {
            *ptr.add(i) = f64::NAN;
        }
    }
}

#[inline]
fn fill_nan_scalar(buf: &mut [f64]) {
    for v in buf.iter_mut() {
        *v = f64::NAN;
    }
}

/// Copy input slice to Array1
///
/// Note: Callers should prefer working with `&[f64]` directly when possible
/// to avoid unnecessary allocation.
///
/// # Arguments
/// * `input` - Slice of f64 values
///
/// # Returns
/// Array1 containing the input values
#[inline]
pub fn to_array(input: &[f64]) -> Array1<f64> {
    Array1::from_vec(input.to_vec())
}

/// Check if all values in an array view are NaN
///
/// # Arguments
/// * `arr` - Array view to check
///
/// # Returns
/// true if all values are NaN
#[inline]
pub fn all_nan(arr: &[f64]) -> bool {
    arr.iter().all(|x| x.is_nan())
}

/// Clamp a value to a minimum threshold
///
/// # Arguments
/// * `value` - The value to clamp
/// * `min` - Minimum threshold
///
/// # Returns
/// The clamped value
#[inline]
pub fn clamp_min(value: f64, min: f64) -> f64 {
    if value < min {
        min
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_true_range() {
        assert_eq!(true_range(10.0, 8.0, 9.0), 2.0);
        assert_eq!(true_range(10.0, 8.0, 12.0), 4.0);
        assert_eq!(true_range(10.0, 8.0, 6.0), 4.0);
    }

    #[test]
    fn test_validate_input() {
        assert!(validate_input(10, 5).is_ok());
        assert!(validate_input(0, 5).is_err());
        assert!(validate_input(3, 5).is_err());
    }

    #[test]
    fn test_validate_param() {
        assert!(validate_param("period", "positive", || 10 > 0).is_ok());
        assert!(validate_param("period", "positive", || -1 > 0).is_err());
    }

    #[test]
    fn test_smoothing_factor() {
        assert!((smoothing_factor(10) - 0.181818).abs() < 1e-5);
        assert!((smoothing_factor(20) - 0.095238).abs() < 1e-5);
    }

    #[test]
    fn test_init_output() {
        let arr = init_output(5);
        assert_eq!(arr.len(), 5);
        assert!(arr.iter().all(|x| x.is_nan()));
    }

    #[test]
    fn test_to_array() {
        let input = vec![1.0, 2.0, 3.0];
        let arr = to_array(&input);
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0], 1.0);
        assert_eq!(arr[1], 2.0);
        assert_eq!(arr[2], 3.0);
    }

    #[test]
    fn test_all_nan() {
        let arr = vec![f64::NAN, f64::NAN];
        assert!(all_nan(&arr));

        let arr = vec![1.0, f64::NAN];
        assert!(!all_nan(&arr));
    }

    #[test]
    fn test_clamp_min() {
        assert_eq!(clamp_min(5.0, 10.0), 10.0);
        assert_eq!(clamp_min(15.0, 10.0), 15.0);
    }
}
