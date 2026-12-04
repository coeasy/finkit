//! Latent factor estimators for return panels.
//!
//! These estimators complement the observed-return models in
//! crate::factor_models. They do not download data or construct portfolios.

use std::fmt;

/// Errors from latent factor estimation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LatentFactorError {
    /// A panel dimension is zero or its flattened length does not match.
    InvalidPanelShape,
    /// The requested number of latent factors is outside the identified range.
    InvalidFactorCount,
    /// Too few complete dates remain after applying the documented mask.
    InsufficientCompleteRows,
    /// A numerical iteration did not produce a finite result.
    NumericalFailure(&'static str),
}

impl fmt::Display for LatentFactorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPanelShape => write!(f, "panel dimensions do not match the input buffer"),
            Self::InvalidFactorCount => write!(f, "factor count is outside the identified range"),
            Self::InsufficientCompleteRows => {
                write!(f, "at least two complete return rows are required")
            }
            Self::NumericalFailure(message) => {
                write!(f, "latent factor estimation failed: {message}")
            }
        }
    }
}

impl std::error::Error for LatentFactorError {}

/// Connor-Korajczyk style principal-component estimate from an excess-return panel.
///
/// Input and output matrices are row-major. A date is included only when every
/// asset return on that row is finite; excluded dates receive NaN factor scores.
/// Loadings have unit Euclidean norm, factor scores are centered returns
/// projected onto those loadings, and each loading's largest-magnitude entry is
/// positive to make signs deterministic.
#[derive(Debug, Clone, PartialEq)]
pub struct AptPcaEstimate {
    /// Factor scores with shape `n_periods × n_factors`.
    pub factors: Vec<f64>,
    /// Static asset loadings with shape `n_assets × n_factors`.
    pub loadings: Vec<f64>,
    /// Sample mean return for each asset over complete rows.
    pub asset_means: Vec<f64>,
    /// Descending sample eigenvalues for the retained factors.
    pub eigenvalues: Vec<f64>,
    /// Retained eigenvalues divided by total panel variance.
    pub explained_variance_ratio: Vec<f64>,
    /// Number of dates used to estimate the model.
    pub observations: usize,
    /// Original panel dimensions.
    pub n_periods: usize,
    /// Original panel dimensions.
    pub n_assets: usize,
    /// Number of retained factors.
    pub n_factors: usize,
}

/// Controls alternating least squares for Instrumented Principal Component
/// Analysis (IPCA).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IpcaConfig {
    /// Number of latent factors.
    pub n_factors: usize,
    /// Maximum number of alternating least-squares iterations.
    pub max_iterations: usize,
    /// Relative residual-sum-of-squares change used for convergence.
    pub tolerance: f64,
    /// Non-negative ridge penalty for the two least-squares updates.
    pub ridge: f64,
}

impl Default for IpcaConfig {
    fn default() -> Self {
        Self {
            n_factors: 5,
            max_iterations: 100,
            tolerance: 1e-7,
            ridge: 0.0,
        }
    }
}

/// Kelly-Pruitt-Su Instrumented Principal Component Analysis estimate.
///
/// Characteristic loadings have shape `n_characteristics × n_factors`. Factor
/// scores have shape `n_periods × n_factors` and are normalized to identity
/// sample covariance. Fitted returns and residuals retain the original
/// time-by-asset shape; rows excluded by the observation mask are NaN.
#[derive(Debug, Clone, PartialEq)]
pub struct IpcaEstimate {
    /// Estimated latent factor scores, row-major time × factor.
    pub factors: Vec<f64>,
    /// Estimated characteristic-to-factor loadings, row-major characteristic × factor.
    pub characteristic_loadings: Vec<f64>,
    /// In-sample fitted returns, row-major time × asset.
    pub fitted_returns: Vec<f64>,
    /// In-sample residuals, row-major time × asset.
    pub residuals: Vec<f64>,
    /// Residual sum of squares over included observations.
    pub residual_sum_squares: f64,
    /// Number of return-characteristic pairs included in estimation.
    pub observations: usize,
    /// Number of alternating least-squares iterations performed.
    pub iterations: usize,
    /// Whether the requested relative-loss tolerance was reached.
    pub converged: bool,
    /// Original panel dimensions.
    pub n_periods: usize,
    /// Original panel dimensions.
    pub n_assets: usize,
    /// Number of supplied characteristics.
    pub n_characteristics: usize,
    /// Number of estimated latent factors.
    pub n_factors: usize,
}

/// Estimate the IPCA model from a row-major time × asset return panel and a
/// time × asset × characteristic tensor.
///
/// A return-characteristic pair is used only when the return and every
/// characteristic are finite. Dates with fewer valid pairs than the requested
/// factor count are excluded. The model has no implicit intercept; include a
/// constant characteristic explicitly when one is required. Factor scores are
/// normalized to identity sample covariance after each loading update, with
/// the inverse transformation applied to the characteristic loadings so fitted
/// values are unchanged. Each loading column is sign-normalized so its
/// largest-magnitude characteristic coefficient is positive. The current
/// normal-equation implementation caps characteristic-count × factor-count
/// at 512 parameters.
///
/// # Errors
///
/// Returns an error when panel dimensions or iteration settings are invalid,
/// too few observations remain, the requested normal equations are singular,
/// or an estimate is non-finite.
#[allow(clippy::too_many_lines)]
pub fn fit_ipca(
    returns: &[f64],
    characteristics: &[f64],
    n_periods: usize,
    n_assets: usize,
    n_characteristics: usize,
    config: IpcaConfig,
) -> Result<IpcaEstimate, LatentFactorError> {
    let Some(return_len) = n_periods.checked_mul(n_assets) else {
        return Err(LatentFactorError::InvalidPanelShape);
    };
    let Some(characteristic_len) = return_len.checked_mul(n_characteristics) else {
        return Err(LatentFactorError::InvalidPanelShape);
    };
    if n_periods == 0
        || n_assets == 0
        || n_characteristics == 0
        || returns.len() != return_len
        || characteristics.len() != characteristic_len
    {
        return Err(LatentFactorError::InvalidPanelShape);
    }
    if config.n_factors == 0 || config.n_factors > n_characteristics {
        return Err(LatentFactorError::InvalidFactorCount);
    }
    if config.max_iterations == 0
        || !config.tolerance.is_finite()
        || config.tolerance <= 0.0
        || !config.ridge.is_finite()
        || config.ridge < 0.0
    {
        return Err(LatentFactorError::NumericalFailure(
            "invalid IPCA iteration or regularization configuration",
        ));
    }

    let n_factors = config.n_factors;
    let n_parameters = n_characteristics
        .checked_mul(n_factors)
        .ok_or(LatentFactorError::InvalidPanelShape)?;
    if n_parameters > 512 {
        return Err(LatentFactorError::NumericalFailure(
            "IPCA currently supports at most 512 characteristic-loading parameters",
        ));
    }

    let valid_assets_by_time: Vec<Vec<usize>> = (0..n_periods)
        .map(|t| {
            (0..n_assets)
                .filter(|&asset| {
                    let observation = t * n_assets + asset;
                    returns[observation].is_finite()
                        && (0..n_characteristics).all(|characteristic| {
                            characteristics[observation * n_characteristics + characteristic]
                                .is_finite()
                        })
                })
                .collect()
        })
        .collect();
    let included_dates: Vec<usize> = (0..n_periods)
        .filter(|&t| valid_assets_by_time[t].len() >= n_factors)
        .collect();
    let observations = included_dates
        .iter()
        .map(|&t| valid_assets_by_time[t].len())
        .sum::<usize>();
    if included_dates.is_empty() || observations < n_parameters {
        return Err(LatentFactorError::InsufficientCompleteRows);
    }

    let mut gamma = initial_loadings(n_characteristics, n_factors);
    let mut factors = vec![f64::NAN; n_periods * n_factors];
    let mut previous_loss = f64::INFINITY;
    let mut residual_sum_squares = f64::INFINITY;
    let mut converged = false;
    let mut iterations = 0;

    for iteration in 0..config.max_iterations {
        factors.fill(f64::NAN);
        estimate_ipca_factors(
            returns,
            characteristics,
            n_assets,
            n_characteristics,
            n_factors,
            &valid_assets_by_time,
            &included_dates,
            &gamma,
            config.ridge,
            &mut factors,
        )?;

        gamma = update_ipca_loadings(
            returns,
            characteristics,
            n_assets,
            n_characteristics,
            n_factors,
            &valid_assets_by_time,
            &included_dates,
            &factors,
            config.ridge,
        )?;
        factors.fill(f64::NAN);
        estimate_ipca_factors(
            returns,
            characteristics,
            n_assets,
            n_characteristics,
            n_factors,
            &valid_assets_by_time,
            &included_dates,
            &gamma,
            config.ridge,
            &mut factors,
        )?;
        normalize_ipca_factors(
            &mut gamma,
            &mut factors,
            n_periods,
            n_characteristics,
            n_factors,
            &included_dates,
        )?;

        residual_sum_squares = ipca_residual_sum_squares(
            returns,
            characteristics,
            n_assets,
            n_characteristics,
            n_factors,
            &valid_assets_by_time,
            &included_dates,
            &gamma,
            &factors,
        );
        iterations = iteration + 1;
        if previous_loss.is_finite() {
            let relative_change = (previous_loss - residual_sum_squares).abs()
                / previous_loss.abs().max(f64::EPSILON);
            if relative_change <= config.tolerance {
                converged = true;
                break;
            }
        }
        previous_loss = residual_sum_squares;
    }

    let mut fitted_returns = vec![f64::NAN; return_len];
    let mut residuals = vec![f64::NAN; return_len];
    for &t in &included_dates {
        for &asset in &valid_assets_by_time[t] {
            let observation = t * n_assets + asset;
            let fitted = ipca_fitted_value(
                characteristics,
                observation,
                n_characteristics,
                n_factors,
                &gamma,
                &factors[t * n_factors..(t + 1) * n_factors],
            );
            fitted_returns[observation] = fitted;
            residuals[observation] = returns[observation] - fitted;
        }
    }

    if !residual_sum_squares.is_finite()
        || gamma.iter().any(|value| !value.is_finite())
        || included_dates.iter().any(|&t| {
            factors[t * n_factors..(t + 1) * n_factors]
                .iter()
                .any(|value| !value.is_finite())
        })
        || included_dates.iter().any(|&t| {
            valid_assets_by_time[t].iter().any(|&asset| {
                let observation = t * n_assets + asset;
                !fitted_returns[observation].is_finite() || !residuals[observation].is_finite()
            })
        })
    {
        return Err(LatentFactorError::NumericalFailure(
            "non-finite IPCA estimate",
        ));
    }

    Ok(IpcaEstimate {
        factors,
        characteristic_loadings: gamma,
        fitted_returns,
        residuals,
        residual_sum_squares,
        observations,
        iterations,
        converged,
        n_periods,
        n_assets,
        n_characteristics,
        n_factors,
    })
}

#[allow(clippy::cast_precision_loss)]
fn dimension_as_f64(value: usize) -> f64 {
    value as f64
}

fn initial_loadings(n_characteristics: usize, n_factors: usize) -> Vec<f64> {
    let mut gamma = vec![0.0; n_characteristics * n_factors];
    for factor in 0..n_factors {
        for characteristic in 0..n_characteristics {
            let index = dimension_as_f64(characteristic + 1) * dimension_as_f64(factor + 1);
            gamma[characteristic * n_factors + factor] =
                (index * 12.9898).sin() + (index * 78.233).cos();
        }
        for previous in 0..factor {
            let dot = (0..n_characteristics)
                .map(|characteristic| {
                    gamma[characteristic * n_factors + factor]
                        * gamma[characteristic * n_factors + previous]
                })
                .sum::<f64>();
            for characteristic in 0..n_characteristics {
                gamma[characteristic * n_factors + factor] -=
                    dot * gamma[characteristic * n_factors + previous];
            }
        }
        let norm = (0..n_characteristics)
            .map(|characteristic| gamma[characteristic * n_factors + factor].powi(2))
            .sum::<f64>()
            .sqrt();
        if norm <= f64::EPSILON {
            for characteristic in 0..n_characteristics {
                gamma[characteristic * n_factors + factor] =
                    if characteristic == factor { 1.0 } else { 0.0 };
            }
        } else {
            for characteristic in 0..n_characteristics {
                gamma[characteristic * n_factors + factor] /= norm;
            }
        }
    }
    gamma
}

#[allow(clippy::too_many_arguments)]
fn estimate_ipca_factors(
    returns: &[f64],
    characteristics: &[f64],
    n_assets: usize,
    n_characteristics: usize,
    n_factors: usize,
    valid_assets_by_time: &[Vec<usize>],
    included_dates: &[usize],
    gamma: &[f64],
    ridge: f64,
    factors: &mut [f64],
) -> Result<(), LatentFactorError> {
    for &t in included_dates {
        let mut normal = vec![0.0; n_factors * n_factors];
        let mut rhs = vec![0.0; n_factors];
        for &asset in &valid_assets_by_time[t] {
            let observation = t * n_assets + asset;
            let mut loading = vec![0.0; n_factors];
            for characteristic in 0..n_characteristics {
                let z = characteristics[observation * n_characteristics + characteristic];
                for factor in 0..n_factors {
                    loading[factor] += z * gamma[characteristic * n_factors + factor];
                }
            }
            for i in 0..n_factors {
                rhs[i] += loading[i] * returns[observation];
                for j in 0..n_factors {
                    normal[i * n_factors + j] += loading[i] * loading[j];
                }
            }
        }
        for i in 0..n_factors {
            normal[i * n_factors + i] += ridge;
        }
        let factor = solve_linear_system(normal, rhs, n_factors)?;
        factors[t * n_factors..(t + 1) * n_factors].copy_from_slice(&factor);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn update_ipca_loadings(
    returns: &[f64],
    characteristics: &[f64],
    n_assets: usize,
    n_characteristics: usize,
    n_factors: usize,
    valid_assets_by_time: &[Vec<usize>],
    included_dates: &[usize],
    factors: &[f64],
    ridge: f64,
) -> Result<Vec<f64>, LatentFactorError> {
    let n_parameters = n_characteristics * n_factors;
    let mut normal = vec![0.0; n_parameters * n_parameters];
    let mut rhs = vec![0.0; n_parameters];
    let mut characteristic_cross = vec![0.0; n_characteristics * n_characteristics];
    let mut characteristic_return = vec![0.0; n_characteristics];

    for &t in included_dates {
        characteristic_cross.fill(0.0);
        characteristic_return.fill(0.0);
        for &asset in &valid_assets_by_time[t] {
            let observation = t * n_assets + asset;
            let z = &characteristics
                [observation * n_characteristics..(observation + 1) * n_characteristics];
            let y = returns[observation];
            for i in 0..n_characteristics {
                characteristic_return[i] += z[i] * y;
                for j in 0..n_characteristics {
                    characteristic_cross[i * n_characteristics + j] += z[i] * z[j];
                }
            }
        }
        let f = &factors[t * n_factors..(t + 1) * n_factors];
        for i in 0..n_characteristics {
            for factor in 0..n_factors {
                let row = i * n_factors + factor;
                rhs[row] += f[factor] * characteristic_return[i];
                for j in 0..n_characteristics {
                    let cross = characteristic_cross[i * n_characteristics + j];
                    for other_factor in 0..n_factors {
                        let column = j * n_factors + other_factor;
                        normal[row * n_parameters + column] += f[factor] * f[other_factor] * cross;
                    }
                }
            }
        }
    }
    for i in 0..n_parameters {
        normal[i * n_parameters + i] += ridge;
    }
    solve_linear_system(normal, rhs, n_parameters)
}

fn solve_linear_system(
    mut matrix: Vec<f64>,
    mut rhs: Vec<f64>,
    n: usize,
) -> Result<Vec<f64>, LatentFactorError> {
    let scale = matrix
        .iter()
        .fold(0.0_f64, |largest, value| largest.max(value.abs()));
    if !scale.is_finite() || scale <= 0.0 {
        return Err(LatentFactorError::NumericalFailure(
            "singular least-squares normal matrix",
        ));
    }
    let threshold = scale * f64::EPSILON * dimension_as_f64(n.max(1)) * 32.0;
    for column in 0..n {
        let pivot = (column..n)
            .max_by(|&left, &right| {
                matrix[left * n + column]
                    .abs()
                    .partial_cmp(&matrix[right * n + column].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(column);
        if matrix[pivot * n + column].abs() <= threshold {
            return Err(LatentFactorError::NumericalFailure(
                "singular least-squares normal matrix",
            ));
        }
        if pivot != column {
            for j in column..n {
                matrix.swap(column * n + j, pivot * n + j);
            }
            rhs.swap(column, pivot);
        }
        let diagonal = matrix[column * n + column];
        for row in (column + 1)..n {
            let multiplier = matrix[row * n + column] / diagonal;
            matrix[row * n + column] = 0.0;
            for j in (column + 1)..n {
                matrix[row * n + j] -= multiplier * matrix[column * n + j];
            }
            rhs[row] -= multiplier * rhs[column];
        }
    }

    let mut solution = vec![0.0; n];
    for row in (0..n).rev() {
        let mut value = rhs[row];
        for column in (row + 1)..n {
            value -= matrix[row * n + column] * solution[column];
        }
        solution[row] = value / matrix[row * n + row];
    }
    if solution.iter().any(|value| !value.is_finite()) {
        return Err(LatentFactorError::NumericalFailure(
            "non-finite least-squares solution",
        ));
    }
    Ok(solution)
}

fn normalize_ipca_factors(
    gamma: &mut [f64],
    factors: &mut [f64],
    n_periods: usize,
    n_characteristics: usize,
    n_factors: usize,
    included_dates: &[usize],
) -> Result<(), LatentFactorError> {
    let mut covariance = vec![0.0; n_factors * n_factors];
    for &t in included_dates {
        for i in 0..n_factors {
            for j in 0..n_factors {
                covariance[i * n_factors + j] +=
                    factors[t * n_factors + i] * factors[t * n_factors + j];
            }
        }
    }
    let denom = dimension_as_f64(included_dates.len());
    for value in &mut covariance {
        *value /= denom;
    }
    let (eigenvalues, eigenvectors) = symmetric_eigen(&covariance, n_factors);
    if eigenvalues
        .iter()
        .any(|value| !value.is_finite() || *value <= f64::EPSILON)
    {
        return Err(LatentFactorError::NumericalFailure(
            "rank-deficient IPCA factor covariance",
        ));
    }

    let mut whitening = vec![0.0; n_factors * n_factors];
    let mut inverse_whitening = vec![0.0; n_factors * n_factors];
    for i in 0..n_factors {
        for j in 0..n_factors {
            for component in 0..n_factors {
                let q_i = eigenvectors[i * n_factors + component];
                let q_j = eigenvectors[j * n_factors + component];
                whitening[i * n_factors + j] += q_i * q_j / eigenvalues[component].sqrt();
                inverse_whitening[i * n_factors + j] += q_i * q_j * eigenvalues[component].sqrt();
            }
        }
    }

    let mut normalized_factors = vec![f64::NAN; n_periods * n_factors];
    for &t in included_dates {
        for target in 0..n_factors {
            normalized_factors[t * n_factors + target] = (0..n_factors)
                .map(|source| {
                    factors[t * n_factors + source] * whitening[source * n_factors + target]
                })
                .sum();
        }
    }
    let mut normalized_gamma = vec![0.0; n_characteristics * n_factors];
    for characteristic in 0..n_characteristics {
        for target in 0..n_factors {
            normalized_gamma[characteristic * n_factors + target] = (0..n_factors)
                .map(|source| {
                    gamma[characteristic * n_factors + source]
                        * inverse_whitening[source * n_factors + target]
                })
                .sum();
        }
    }
    for component in 0..n_factors {
        let pivot = (0..n_characteristics)
            .max_by(|&left, &right| {
                normalized_gamma[left * n_factors + component]
                    .abs()
                    .partial_cmp(&normalized_gamma[right * n_factors + component].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0);
        if normalized_gamma[pivot * n_factors + component] < 0.0 {
            for characteristic in 0..n_characteristics {
                normalized_gamma[characteristic * n_factors + component] =
                    -normalized_gamma[characteristic * n_factors + component];
            }
            for &t in included_dates {
                normalized_factors[t * n_factors + component] =
                    -normalized_factors[t * n_factors + component];
            }
        }
    }
    gamma.copy_from_slice(&normalized_gamma);
    factors.copy_from_slice(&normalized_factors);
    Ok(())
}

fn ipca_fitted_value(
    characteristics: &[f64],
    observation: usize,
    n_characteristics: usize,
    n_factors: usize,
    gamma: &[f64],
    factor: &[f64],
) -> f64 {
    let mut fitted = 0.0;
    for characteristic in 0..n_characteristics {
        let z = characteristics[observation * n_characteristics + characteristic];
        for component in 0..n_factors {
            fitted += z * gamma[characteristic * n_factors + component] * factor[component];
        }
    }
    fitted
}

#[allow(clippy::too_many_arguments)]
fn ipca_residual_sum_squares(
    returns: &[f64],
    characteristics: &[f64],
    n_assets: usize,
    n_characteristics: usize,
    n_factors: usize,
    valid_assets_by_time: &[Vec<usize>],
    included_dates: &[usize],
    gamma: &[f64],
    factors: &[f64],
) -> f64 {
    let mut loss = 0.0;
    for &t in included_dates {
        for &asset in &valid_assets_by_time[t] {
            let observation = t * n_assets + asset;
            let error = returns[observation]
                - ipca_fitted_value(
                    characteristics,
                    observation,
                    n_characteristics,
                    n_factors,
                    gamma,
                    &factors[t * n_factors..(t + 1) * n_factors],
                );
            loss += error * error;
        }
    }
    loss
}

/// Estimate latent factors and static loadings from a row-major time × asset
/// excess-return panel using a covariance-equivalent principal-components fit.
///
/// The eigensystem is computed in the smaller of the time and asset dimensions.
/// This avoids allocating an `n_assets × n_assets` covariance matrix when the
/// sample is shorter than the cross-section.
///
/// # Errors
///
/// Returns an error when dimensions do not match, fewer than two complete
/// dates remain, the factor count is invalid, or the numeric result is not
/// finite.
#[allow(clippy::too_many_lines)]
pub fn fit_apt_pca(
    returns: &[f64],
    n_periods: usize,
    n_assets: usize,
    n_factors: usize,
) -> Result<AptPcaEstimate, LatentFactorError> {
    let Some(expected) = n_periods.checked_mul(n_assets) else {
        return Err(LatentFactorError::InvalidPanelShape);
    };
    if n_periods == 0 || n_assets == 0 || returns.len() != expected {
        return Err(LatentFactorError::InvalidPanelShape);
    }

    let complete_rows: Vec<usize> = returns
        .chunks_exact(n_assets)
        .enumerate()
        .filter_map(|(t, row)| row.iter().all(|x| x.is_finite()).then_some(t))
        .collect();
    let observations = complete_rows.len();
    if observations < 2 {
        return Err(LatentFactorError::InsufficientCompleteRows);
    }
    if n_factors == 0 || n_factors > observations.min(n_assets) {
        return Err(LatentFactorError::InvalidFactorCount);
    }

    let mut asset_means = vec![0.0; n_assets];
    for &t in &complete_rows {
        for asset in 0..n_assets {
            asset_means[asset] += returns[t * n_assets + asset];
        }
    }
    for mean in &mut asset_means {
        *mean /= dimension_as_f64(observations);
    }

    let mut centered = Vec::with_capacity(observations * n_assets);
    for &t in &complete_rows {
        let row_start = t * n_assets;
        for asset in 0..n_assets {
            centered.push(returns[row_start + asset] - asset_means[asset]);
        }
    }

    let denom = dimension_as_f64(observations - 1);
    let (eigenvalues, eigenvectors, time_basis) = if n_assets <= observations {
        let mut covariance = vec![0.0; n_assets * n_assets];
        for t in 0..observations {
            let row = &centered[t * n_assets..(t + 1) * n_assets];
            for i in 0..n_assets {
                for j in i..n_assets {
                    let value = row[i] * row[j] / denom;
                    covariance[i * n_assets + j] += value;
                    if i != j {
                        covariance[j * n_assets + i] += value;
                    }
                }
            }
        }
        let (values, vectors) = symmetric_eigen(&covariance, n_assets);
        (values, vectors, false)
    } else {
        let mut gram = vec![0.0; observations * observations];
        for i in 0..observations {
            let row_i = &centered[i * n_assets..(i + 1) * n_assets];
            for j in i..observations {
                let row_j = &centered[j * n_assets..(j + 1) * n_assets];
                let dot = row_i.iter().zip(row_j).map(|(a, b)| a * b).sum::<f64>() / denom;
                gram[i * observations + j] = dot;
                gram[j * observations + i] = dot;
            }
        }
        let (values, vectors) = symmetric_eigen(&gram, observations);
        (values, vectors, true)
    };

    let retained_eigenvalues: Vec<f64> = eigenvalues
        .iter()
        .take(n_factors)
        .map(|value| value.max(0.0))
        .collect();
    let total_variance = centered.iter().map(|value| value * value).sum::<f64>() / denom;
    let explained_variance_ratio = retained_eigenvalues
        .iter()
        .map(|value| {
            if total_variance > 0.0 {
                value / total_variance
            } else {
                0.0
            }
        })
        .collect();

    let mut loadings = vec![0.0; n_assets * n_factors];
    for component in 0..n_factors {
        if time_basis {
            let eigenvalue = retained_eigenvalues[component];
            if eigenvalue > f64::EPSILON {
                let scale = (dimension_as_f64(observations - 1) * eigenvalue).sqrt();
                for asset in 0..n_assets {
                    let mut projection = 0.0;
                    for t in 0..observations {
                        projection += centered[t * n_assets + asset]
                            * eigenvectors[t * observations + component];
                    }
                    loadings[asset * n_factors + component] = projection / scale;
                }
            }
        } else {
            for asset in 0..n_assets {
                loadings[asset * n_factors + component] =
                    eigenvectors[asset * n_assets + component];
            }
        }

        let pivot = (0..n_assets)
            .max_by(|&left, &right| {
                loadings[left * n_factors + component]
                    .abs()
                    .partial_cmp(&loadings[right * n_factors + component].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0);
        if loadings[pivot * n_factors + component] < 0.0 {
            for asset in 0..n_assets {
                loadings[asset * n_factors + component] = -loadings[asset * n_factors + component];
            }
        }
    }

    let mut factors = vec![f64::NAN; n_periods * n_factors];
    for (row_index, &t) in complete_rows.iter().enumerate() {
        for component in 0..n_factors {
            let score = (0..n_assets)
                .map(|asset| {
                    centered[row_index * n_assets + asset] * loadings[asset * n_factors + component]
                })
                .sum::<f64>();
            factors[t * n_factors + component] = score;
        }
    }

    if complete_rows.iter().any(|&t| {
        factors[t * n_factors..(t + 1) * n_factors]
            .iter()
            .any(|value| !value.is_finite())
    }) || loadings.iter().any(|value| !value.is_finite())
        || asset_means.iter().any(|value| !value.is_finite())
    {
        return Err(LatentFactorError::NumericalFailure(
            "non-finite factor score or loading",
        ));
    }

    Ok(AptPcaEstimate {
        factors,
        loadings,
        asset_means,
        eigenvalues: retained_eigenvalues,
        explained_variance_ratio,
        observations,
        n_periods,
        n_assets,
        n_factors,
    })
}

/// Cyclic Jacobi decomposition of a symmetric row-major matrix.
/// The eigenvector matrix is row-major, with eigenvectors in its columns.
#[allow(clippy::many_single_char_names)]
fn symmetric_eigen(matrix: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut a = matrix.to_vec();
    let mut vectors = vec![0.0; n * n];
    for i in 0..n {
        vectors[i * n + i] = 1.0;
    }
    if n < 2 {
        return (if n == 0 { Vec::new() } else { vec![a[0]] }, vectors);
    }

    let scale = a
        .iter()
        .fold(0.0_f64, |largest, value| largest.max(value.abs()));
    let tolerance = scale * 1e-13;
    if scale > 0.0 {
        for _ in 0..64 {
            let mut max_off_diagonal = 0.0_f64;
            for p in 0..n {
                for q in (p + 1)..n {
                    let apq = a[p * n + q];
                    max_off_diagonal = max_off_diagonal.max(apq.abs());
                    if apq.abs() <= tolerance {
                        continue;
                    }

                    let app = a[p * n + p];
                    let aqq = a[q * n + q];
                    let tau = (aqq - app) / (2.0 * apq);
                    let t = if tau >= 0.0 {
                        1.0 / (tau + (1.0 + tau * tau).sqrt())
                    } else {
                        -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                    };
                    let c = 1.0 / (1.0 + t * t).sqrt();
                    let s = t * c;
                    a[p * n + p] = app - t * apq;
                    a[q * n + q] = aqq + t * apq;
                    a[p * n + q] = 0.0;
                    a[q * n + p] = 0.0;

                    for k in 0..n {
                        if k == p || k == q {
                            continue;
                        }
                        let akp = a[k * n + p];
                        let akq = a[k * n + q];
                        let rotated_left = c * akp - s * akq;
                        let rotated_right = s * akp + c * akq;
                        a[k * n + p] = rotated_left;
                        a[p * n + k] = rotated_left;
                        a[k * n + q] = rotated_right;
                        a[q * n + k] = rotated_right;
                    }

                    for k in 0..n {
                        let vkp = vectors[k * n + p];
                        let vkq = vectors[k * n + q];
                        vectors[k * n + p] = c * vkp - s * vkq;
                        vectors[k * n + q] = s * vkp + c * vkq;
                    }
                }
            }
            if max_off_diagonal <= tolerance {
                break;
            }
        }
    }

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&left, &right| {
        a[right * n + right]
            .partial_cmp(&a[left * n + left])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let eigenvalues = order.iter().map(|&i| a[i * n + i]).collect();
    let mut sorted_vectors = vec![0.0; n * n];
    for (component, &source) in order.iter().enumerate() {
        for row in 0..n {
            sorted_vectors[row * n + component] = vectors[row * n + source];
        }
    }
    (eigenvalues, sorted_vectors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_low_rank_panel(n_periods: usize, n_assets: usize) -> Vec<f64> {
        let mut output = Vec::with_capacity(n_periods * n_assets);
        for t in 0..n_periods {
            let f1 = (t as f64 * 0.17).sin();
            let f2 = (t as f64 * 0.11).cos();
            for asset in 0..n_assets {
                let loading1 = (asset + 1) as f64 / n_assets as f64;
                let loading2 = ((asset * 7 + 3) % n_assets) as f64 / n_assets as f64;
                output.push(0.02 * (asset as f64) + loading1 * f1 + loading2 * f2);
            }
        }
        output
    }

    fn reconstruction_error(estimate: &AptPcaEstimate, input: &[f64]) -> f64 {
        let mut largest = 0.0_f64;
        for t in 0..estimate.n_periods {
            for asset in 0..estimate.n_assets {
                let fitted = (0..estimate.n_factors)
                    .map(|component| {
                        estimate.factors[t * estimate.n_factors + component]
                            * estimate.loadings[asset * estimate.n_factors + component]
                    })
                    .sum::<f64>();
                let centered = input[t * estimate.n_assets + asset] - estimate.asset_means[asset];
                largest = largest.max((fitted - centered).abs());
            }
        }
        largest
    }

    fn make_ipca_panel(n_periods: usize, n_assets: usize) -> (Vec<f64>, Vec<f64>) {
        let n_characteristics = 3;
        let gamma = [[0.7, 0.2], [0.3, -0.4], [-0.2, 0.5]];
        let mut returns = Vec::with_capacity(n_periods * n_assets);
        let mut characteristics = Vec::with_capacity(n_periods * n_assets * n_characteristics);
        for t in 0..n_periods {
            let f = [
                (t as f64 * 0.25).sin() + 0.4 * (t as f64 * 0.07).cos(),
                (t as f64 * 0.16).cos() + 0.3 * (t as f64 * 0.09).sin(),
            ];
            for asset in 0..n_assets {
                let z = [
                    1.0,
                    (asset as f64 * 0.31).sin() + 0.1 * (t as f64 * 0.09).cos(),
                    (asset as f64 * 0.23).cos() + 0.05 * (t as f64 * 0.17).sin(),
                ];
                characteristics.extend(z);
                let fitted = (0..n_characteristics)
                    .flat_map(|characteristic| {
                        (0..2).map(move |factor| {
                            z[characteristic] * gamma[characteristic][factor] * f[factor]
                        })
                    })
                    .sum();
                returns.push(fitted);
            }
        }
        (returns, characteristics)
    }

    #[test]
    fn apt_pca_recovers_low_rank_panel_when_assets_are_the_smaller_dimension() {
        let panel = make_low_rank_panel(80, 6);
        let estimate = fit_apt_pca(&panel, 80, 6, 2).unwrap();
        assert_eq!(estimate.observations, 80);
        assert_eq!(estimate.factors.len(), 160);
        assert_eq!(estimate.loadings.len(), 12);
        assert!(reconstruction_error(&estimate, &panel) < 1e-10);
        assert!(estimate.eigenvalues[0] >= estimate.eigenvalues[1]);
        assert!(estimate.explained_variance_ratio.iter().sum::<f64>() > 0.999999999);
    }

    #[test]
    fn apt_pca_uses_time_gram_and_masks_incomplete_dates() {
        let mut panel = make_low_rank_panel(6, 20);
        panel[2 * 20 + 3] = f64::NAN;
        let estimate = fit_apt_pca(&panel, 6, 20, 2).unwrap();
        assert_eq!(estimate.observations, 5);
        assert!(estimate.factors[2 * 2].is_nan());
        for t in [0, 1, 3, 4, 5] {
            assert!(estimate.factors[t * 2].is_finite());
        }

        let mut complete = panel.clone();
        complete[2 * 20 + 3] = 0.0;
        assert!(reconstruction_error(&estimate, &complete) < 1e-10);
    }

    #[test]
    fn apt_pca_rejects_invalid_shape_and_factor_count() {
        assert_eq!(
            fit_apt_pca(&[1.0, 2.0], 1, 3, 1).unwrap_err(),
            LatentFactorError::InvalidPanelShape
        );
        let panel = make_low_rank_panel(4, 3);
        assert_eq!(
            fit_apt_pca(&panel, 4, 3, 4).unwrap_err(),
            LatentFactorError::InvalidFactorCount
        );
    }

    #[test]
    fn ipca_recovers_synthetic_characteristic_instrumented_factors() {
        let (mut returns, characteristics) = make_ipca_panel(72, 48);
        returns[10 * 48 + 2] = f64::NAN;
        let estimate = fit_ipca(
            &returns,
            &characteristics,
            72,
            48,
            3,
            IpcaConfig {
                n_factors: 2,
                max_iterations: 200,
                tolerance: 1e-9,
                ridge: 0.0,
            },
        )
        .unwrap();

        assert_eq!(estimate.observations, 72 * 48 - 1);
        assert!(estimate.converged);
        assert!(estimate.residual_sum_squares < 1e-12);
        assert!(estimate.residuals[10 * 48 + 2].is_nan());
        assert_eq!(estimate.characteristic_loadings.len(), 6);
        for component in 0..2 {
            let pivot = (0..3)
                .max_by(|&left, &right| {
                    estimate.characteristic_loadings[left * 2 + component]
                        .abs()
                        .partial_cmp(&estimate.characteristic_loadings[right * 2 + component].abs())
                        .unwrap()
                })
                .unwrap();
            assert!(estimate.characteristic_loadings[pivot * 2 + component] > 0.0);
        }

        let mut covariance = [[0.0; 2]; 2];
        for t in 0..72 {
            for i in 0..2 {
                for j in 0..2 {
                    covariance[i][j] +=
                        estimate.factors[t * 2 + i] * estimate.factors[t * 2 + j] / 72.0;
                }
            }
        }
        assert!((covariance[0][0] - 1.0).abs() < 1e-9);
        assert!((covariance[1][1] - 1.0).abs() < 1e-9);
        assert!(covariance[0][1].abs() < 1e-9);
    }
}
