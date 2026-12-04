//! Canonical empirical asset-pricing model specifications and exposure fits.
//!
//! This module is deliberately separate from [`crate::factors`]: these models
//! describe portfolio factor-return series, not per-security technical alpha
//! formulas. Callers supply aligned excess asset returns and factor returns;
//! the model catalog validates the required factor columns and fits OLS with an
//! intercept. Dataset acquisition and portfolio construction remain explicit
//! data-provider responsibilities.

use crate::math::regression;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A named factor-return model and its ordered factor columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactorModelSpec {
    /// Stable machine-readable identifier.
    pub id: &'static str,
    /// Human-readable model name.
    pub name: &'static str,
    /// Ordered input columns expected from the source data.
    pub factors: &'static [&'static str],
    /// Authoritative model description or data page.
    pub source: &'static str,
    /// Dependent returns supplied to [`fit_factor_model`] must be excess returns.
    pub dependent_returns_are_excess: bool,
}

/// Stable model identifiers exposed by Rust and Python.
pub const FACTOR_MODEL_NAMES: &[&str] = &[
    "fama_french_3",
    "carhart_4",
    "fama_french_5",
    "fama_french_6",
    "hou_xue_zhang_q4",
    "hou_xue_zhang_q5",
    "liu_stambaugh_yuan_ch3",
    "liu_stambaugh_yuan_ch4",
    "pastor_stambaugh_4",
    "pastor_stambaugh_traded_4",
    "stambaugh_yuan_4",
    "dhs_behavioral_3",
    "fung_hsieh_7",
];

const FF3: FactorModelSpec = FactorModelSpec {
    id: "fama_french_3",
    name: "Fama-French Three-Factor Model",
    factors: &["mkt_rf", "smb", "hml"],
    source: "https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html",
    dependent_returns_are_excess: true,
};

const CARHART4: FactorModelSpec = FactorModelSpec {
    id: "carhart_4",
    name: "Carhart Four-Factor Model",
    factors: &["mkt_rf", "smb", "hml", "umd"],
    source: "https://doi.org/10.1111/j.1540-6261.1997.tb03808.x",
    dependent_returns_are_excess: true,
};

const FF5: FactorModelSpec = FactorModelSpec {
    id: "fama_french_5",
    name: "Fama-French Five-Factor Model",
    factors: &["mkt_rf", "smb", "hml", "rmw", "cma"],
    source: "https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html",
    dependent_returns_are_excess: true,
};

const FF6: FactorModelSpec = FactorModelSpec {
    id: "fama_french_6",
    name: "Fama-French Five-Factor Plus Momentum Model",
    factors: &["mkt_rf", "smb", "hml", "rmw", "cma", "umd"],
    source: "https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html",
    dependent_returns_are_excess: true,
};

const Q4: FactorModelSpec = FactorModelSpec {
    id: "hou_xue_zhang_q4",
    name: "Hou-Xue-Zhang q-Factor Model",
    factors: &["mkt", "me", "ia", "roe"],
    source: "https://global-q.org/",
    dependent_returns_are_excess: true,
};

const Q5: FactorModelSpec = FactorModelSpec {
    id: "hou_xue_zhang_q5",
    name: "Hou-Xue-Zhang q5 Model",
    factors: &["mkt", "me", "ia", "roe", "eg"],
    source: "https://global-q.org/",
    dependent_returns_are_excess: true,
};

const CH3: FactorModelSpec = FactorModelSpec {
    id: "liu_stambaugh_yuan_ch3",
    name: "Liu-Stambaugh-Yuan Chinese Three-Factor Model",
    factors: &["mkt", "smb", "vmg"],
    source: "https://doi.org/10.1016/j.jfineco.2019.03.008",
    dependent_returns_are_excess: true,
};

const CH4: FactorModelSpec = FactorModelSpec {
    id: "liu_stambaugh_yuan_ch4",
    name: "Liu-Stambaugh-Yuan Chinese Four-Factor Model",
    factors: &["mkt", "smb", "vmg", "pmo"],
    source: "https://doi.org/10.1016/j.jfineco.2019.03.008",
    dependent_returns_are_excess: true,
};

const PS4: FactorModelSpec = FactorModelSpec {
    id: "pastor_stambaugh_4",
    name: "Pastor-Stambaugh Nontraded Liquidity Four-Factor Model",
    factors: &["mkt", "smb", "hml", "liq_ps"],
    source: "https://doi.org/10.1086/374184",
    dependent_returns_are_excess: true,
};

const PS4_TRADED: FactorModelSpec = FactorModelSpec {
    id: "pastor_stambaugh_traded_4",
    name: "Pastor-Stambaugh Traded Liquidity Four-Factor Model",
    factors: &["mkt", "smb", "hml", "liq_ps_traded"],
    source: "https://faculty.chicagobooth.edu/lubos-pastor/data",
    dependent_returns_are_excess: true,
};

const SY4: FactorModelSpec = FactorModelSpec {
    id: "stambaugh_yuan_4",
    name: "Stambaugh-Yuan Mispricing Four-Factor Model",
    factors: &["mkt", "smb", "mgmt", "perf"],
    source: "https://papers.ssrn.com/abstract=2626701",
    dependent_returns_are_excess: true,
};

const DHS_BF3: FactorModelSpec = FactorModelSpec {
    id: "dhs_behavioral_3",
    name: "Daniel-Hirshleifer-Sun Behavioral Three-Factor Model",
    factors: &["mkt_rf", "fin", "pead"],
    source: "https://doi.org/10.1093/rfs/hhz069",
    dependent_returns_are_excess: true,
};

const FH7: FactorModelSpec = FactorModelSpec {
    id: "fung_hsieh_7",
    name: "Fung-Hsieh Seven-Factor Hedge Fund Model",
    factors: &[
        "snprf", "scmlc", "bd10ret", "baamtsy", "ptfsbd", "ptfsfx", "ptfscom",
    ],
    source: "https://people.duke.edu/~dah7/HFRFData.htm",
    dependent_returns_are_excess: true,
};

const SPECS: &[FactorModelSpec] = &[
    FF3, CARHART4, FF5, FF6, Q4, Q5, CH3, CH4, PS4, PS4_TRADED, SY4, DHS_BF3, FH7,
];

/// Errors raised while resolving or fitting a canonical factor model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactorModelError {
    /// The requested model identifier is not in the catalog.
    UnknownModel(String),
    /// A model-required return column is absent.
    MissingFactor(String),
    /// An input factor is not part of the requested model.
    UnexpectedFactor(String),
    /// Two case-insensitive names refer to the same factor column.
    DuplicateFactor(String),
    /// OLS could not fit the supplied aligned observations.
    Regression(String),
}

impl fmt::Display for FactorModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownModel(name) => write!(f, "unknown factor model `{name}`"),
            Self::MissingFactor(name) => write!(f, "missing required factor return `{name}`"),
            Self::UnexpectedFactor(name) => write!(f, "unexpected factor return `{name}`"),
            Self::DuplicateFactor(name) => {
                write!(
                    f,
                    "duplicate factor return column after case normalization: `{name}`"
                )
            }
            Self::Regression(message) => write!(f, "factor-model regression failed: {message}"),
        }
    }
}

impl std::error::Error for FactorModelError {}

/// OLS exposure result for one asset or portfolio.
#[derive(Debug, Clone, PartialEq)]
pub struct FactorModelFit {
    /// Canonical model identifier.
    pub model: &'static str,
    /// Intercept (alpha) in the same return units as the supplied observations.
    pub intercept: f64,
    /// Factor loadings in the model's canonical factor order.
    pub exposures: Vec<(&'static str, f64)>,
    /// In-sample coefficient of determination.
    pub r_squared: f64,
    /// Residuals aligned to the input rows; excluded non-finite rows are NaN.
    pub residuals: Vec<f64>,
    /// Number of rows used by OLS after dropping any row with a non-finite value.
    pub observations: usize,
}

/// OLS fit for a caller-defined factor set, including licensed risk-model
/// columns supplied by the caller.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomFactorExposureFit {
    /// Intercept (alpha) in the supplied return units.
    pub intercept: f64,
    /// Factor loadings sorted by normalized (lowercase) factor name.
    pub exposures: Vec<(String, f64)>,
    /// In-sample coefficient of determination.
    pub r_squared: f64,
    /// Residuals aligned to input rows; omitted rows contain NaN.
    pub residuals: Vec<f64>,
    /// Number of finite rows used by OLS.
    pub observations: usize,
}

/// Return all canonical factor-return model specifications.
pub fn factor_model_specs() -> &'static [FactorModelSpec] {
    SPECS
}

/// Resolve a model name or short alias case-insensitively.
pub fn factor_model_spec(name: &str) -> Result<&'static FactorModelSpec, FactorModelError> {
    let key = name.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    let id = match key.as_str() {
        "ff3" | "fama_french_3" | "fama_french_three_factor" => "fama_french_3",
        "carhart4" | "carhart_4" => "carhart_4",
        "ff5" | "fama_french_5" | "fama_french_five_factor" => "fama_french_5",
        "ff6" | "fama_french_6" | "fama_french_five_plus_momentum" => "fama_french_6",
        "q4" | "hou_xue_zhang_q4" | "q_factor" => "hou_xue_zhang_q4",
        "q5" | "hou_xue_zhang_q5" => "hou_xue_zhang_q5",
        "ch3" | "liu_stambaugh_yuan_ch3" | "chinese_three_factor" => "liu_stambaugh_yuan_ch3",
        "ch4" | "liu_stambaugh_yuan_ch4" | "chinese_four_factor" => "liu_stambaugh_yuan_ch4",
        "ps4" | "pastor_stambaugh_4" | "pastor_stambaugh_liquidity" => "pastor_stambaugh_4",
        "ps4_traded" | "pastor_stambaugh_traded_4" => "pastor_stambaugh_traded_4",
        "sy4" | "stambaugh_yuan_4" | "mispricing_four_factor" => "stambaugh_yuan_4",
        "dhs_bf3" | "dhs_behavioral_3" | "daniel_hirshleifer_sun_3" => "dhs_behavioral_3",
        "fh7" | "fung_hsieh_7" | "fung_hsieh_seven_factor" => "fung_hsieh_7",
        _ => return Err(FactorModelError::UnknownModel(name.to_string())),
    };
    SPECS
        .iter()
        .find(|spec| spec.id == id)
        .ok_or_else(|| FactorModelError::UnknownModel(name.to_string()))
}

/// Fit OLS exposures to caller-supplied factor-return columns.
///
/// This is the generic path for additional academic factors or user-licensed
/// factor sets which do not have a canonical specification in the built-in
/// model catalog.
/// Names are trimmed and normalized to lowercase; duplicate normalized names
/// are rejected. At least one factor column is required.
pub fn fit_factor_exposures(
    asset_excess_returns: &[f64],
    factor_returns: &BTreeMap<String, &[f64]>,
) -> Result<CustomFactorExposureFit, FactorModelError> {
    if factor_returns.is_empty() {
        return Err(FactorModelError::Regression(
            "at least one factor return column is required".to_string(),
        ));
    }

    let mut normalized = BTreeMap::new();
    for (name, values) in factor_returns {
        let key = name.trim().to_lowercase();
        if key.is_empty() {
            return Err(FactorModelError::Regression(
                "factor return column names cannot be empty".to_string(),
            ));
        }
        if normalized.insert(key.clone(), *values).is_some() {
            return Err(FactorModelError::DuplicateFactor(key));
        }
    }

    let columns: Vec<&[f64]> = normalized.values().copied().collect();
    let regression = regression::ols(asset_excess_returns, &columns)
        .map_err(|error| FactorModelError::Regression(error.to_string()))?;
    let exposures = normalized
        .keys()
        .cloned()
        .zip(regression.coefficients.iter().copied())
        .collect();

    Ok(CustomFactorExposureFit {
        intercept: regression.intercept,
        exposures,
        r_squared: regression.r_squared,
        residuals: regression.residuals,
        observations: regression.observations,
    })
}

/// Fit a canonical linear factor model from aligned excess return series.
///
/// Factor columns are matched case-insensitively, but every required factor
/// must be supplied exactly once and extra columns are rejected. OLS omits any
/// row where the dependent return or one factor return is non-finite.
pub fn fit_factor_model(
    model: &str,
    asset_excess_returns: &[f64],
    factor_returns: &BTreeMap<String, &[f64]>,
) -> Result<FactorModelFit, FactorModelError> {
    let spec = factor_model_spec(model)?;
    let mut normalized = BTreeMap::new();
    for (name, values) in factor_returns {
        let key = name.trim().to_ascii_lowercase();
        if normalized.insert(key.clone(), *values).is_some() {
            return Err(FactorModelError::DuplicateFactor(key));
        }
    }

    let required: BTreeSet<&str> = spec.factors.iter().copied().collect();
    for name in &required {
        if !normalized.contains_key(*name) {
            return Err(FactorModelError::MissingFactor((*name).to_string()));
        }
    }
    if let Some(unexpected) = normalized
        .keys()
        .find(|name| !required.contains(name.as_str()))
    {
        return Err(FactorModelError::UnexpectedFactor(unexpected.clone()));
    }

    let columns: Vec<&[f64]> = spec
        .factors
        .iter()
        .map(|name| {
            *normalized
                .get(*name)
                .expect("required factor was validated")
        })
        .collect();
    let regression = regression::ols(asset_excess_returns, &columns)
        .map_err(|error| FactorModelError::Regression(error.to_string()))?;
    let exposures = spec
        .factors
        .iter()
        .copied()
        .zip(regression.coefficients.iter().copied())
        .collect();

    Ok(FactorModelFit {
        model: spec.id,
        intercept: regression.intercept,
        exposures,
        r_squared: regression.r_squared,
        residuals: regression.residuals,
        observations: regression.observations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_canonical_factor_order() {
        assert_eq!(factor_model_spec("FF3").unwrap().id, "fama_french_3");
        assert_eq!(
            factor_model_spec("carhart 4").unwrap().factors,
            &["mkt_rf", "smb", "hml", "umd"]
        );
        assert_eq!(factor_model_specs().len(), FACTOR_MODEL_NAMES.len());
        assert_eq!(
            factor_model_spec("FH7").unwrap().factors,
            &["snprf", "scmlc", "bd10ret", "baamtsy", "ptfsbd", "ptfsfx", "ptfscom"]
        );
        assert_eq!(
            factor_model_spec("PS4").unwrap().factors,
            &["mkt", "smb", "hml", "liq_ps"]
        );
        assert_eq!(
            factor_model_spec("ps4 traded").unwrap().factors,
            &["mkt", "smb", "hml", "liq_ps_traded"]
        );
        assert_eq!(
            factor_model_spec("CH3").unwrap().factors,
            &["mkt", "smb", "vmg"]
        );
        assert_eq!(
            factor_model_spec("CH4").unwrap().factors,
            &["mkt", "smb", "vmg", "pmo"]
        );
    }

    #[test]
    fn resolves_dhs_behavioral_factor_columns() {
        assert_eq!(
            factor_model_spec("dhs_bf3").unwrap().factors,
            &["mkt_rf", "fin", "pead"]
        );
    }

    #[test]
    fn fits_carhart_with_missing_rows_and_recovers_exposures() {
        let mkt = [0.01, 0.02, f64::NAN, -0.01, 0.03, 0.00, 0.04];
        let smb = [0.02, -0.01, 0.02, 0.03, 0.01, -0.02, 0.00];
        let hml = [-0.01, 0.03, 0.01, 0.00, -0.02, 0.02, 0.01];
        let umd = [0.03, 0.00, -0.02, 0.01, 0.02, -0.01, -0.03];
        let y: Vec<f64> = (0..mkt.len())
            .map(|index| {
                0.001 + 1.2 * mkt[index] - 0.4 * smb[index] + 0.7 * hml[index] + 0.25 * umd[index]
            })
            .collect();
        let factors = BTreeMap::from([
            ("mkt_rf".to_string(), mkt.as_slice()),
            ("smb".to_string(), smb.as_slice()),
            ("hml".to_string(), hml.as_slice()),
            ("umd".to_string(), umd.as_slice()),
        ]);
        let fit = fit_factor_model("carhart4", &y, &factors).unwrap();
        assert_eq!(fit.observations, 6);
        assert!((fit.intercept - 0.001).abs() < 1e-10);
        for ((_, actual), expected) in fit.exposures.iter().zip([1.2, -0.4, 0.7, 0.25]) {
            assert!((*actual - expected).abs() < 1e-10);
        }
        assert!(fit.residuals[2].is_nan());
        assert!(fit.r_squared > 0.999999999);
    }

    #[test]
    fn fits_user_defined_factor_columns() {
        let market = [0.01, 0.02, -0.01, 0.03, 0.00, 0.04];
        let industry = [0.02, -0.01, 0.03, 0.01, -0.02, 0.00];
        let y: Vec<f64> = (0..market.len())
            .map(|index| 0.001 + 1.2 * market[index] - 0.4 * industry[index])
            .collect();
        let factors = BTreeMap::from([
            ("MKT_US".to_string(), market.as_slice()),
            ("industry_energy".to_string(), industry.as_slice()),
        ]);
        let fit = fit_factor_exposures(&y, &factors).unwrap();
        assert_eq!(fit.exposures[0].0, "industry_energy");
        assert_eq!(fit.exposures[1].0, "mkt_us");
        assert!((fit.intercept - 0.001).abs() < 1e-10);
        assert!((fit.exposures[0].1 + 0.4).abs() < 1e-10);
        assert!((fit.exposures[1].1 - 1.2).abs() < 1e-10);
        assert!(fit.r_squared > 0.999999999);
    }

    #[test]
    fn requires_exact_factor_columns() {
        let empty = BTreeMap::new();
        assert!(matches!(
            fit_factor_model("ff3", &[0.1, 0.2], &empty),
            Err(FactorModelError::MissingFactor(_))
        ));
        let factors = BTreeMap::from([
            ("mkt_rf".to_string(), &[1.0, 2.0][..]),
            ("smb".to_string(), &[2.0, 3.0][..]),
            ("hml".to_string(), &[3.0, 4.0][..]),
            ("umd".to_string(), &[4.0, 5.0][..]),
        ]);
        assert!(matches!(
            fit_factor_model("ff3", &[0.1, 0.2], &factors),
            Err(FactorModelError::UnexpectedFactor(_))
        ));
    }
}
