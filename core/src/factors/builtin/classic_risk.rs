//! Daily return risk characteristics and a one-month MAX-return proxy.
//!
//! The caller supplies point-in-time simple returns and market returns. The
//! rolling volatility is sample standard deviation in daily-return units;
//! it is not annualized. The 21-session MAX window proxies the previous
//! calendar month. Neither signal constructs source-paper portfolios.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

const FORMULAS: &[(&str, &str, FactorDirection)] = &[
    (
        "MARKET_BETA_252D",
        "CORREL(RETURNS, MARKET_RETURNS, 252)*STDDEV_SAMPLE(RETURNS, 252)/STDDEV_SAMPLE(MARKET_RETURNS, 252)",
        FactorDirection::Neutral,
    ),
    (
        "MAX_DAILY_RETURN_21D",
        "MAX(RETURNS, 21)",
        FactorDirection::LowerBetter,
    ),
    (
        "REALIZED_VOL_21D",
        "STDDEV_SAMPLE(RETURNS, 21)",
        FactorDirection::LowerBetter,
    ),
    (
        "REALIZED_VOL_63D",
        "STDDEV_SAMPLE(RETURNS, 63)",
        FactorDirection::LowerBetter,
    ),
    (
        "REALIZED_VOL_252D",
        "STDDEV_SAMPLE(RETURNS, 252)",
        FactorDirection::LowerBetter,
    ),
];

/// Build the cached daily-risk and MAX-return characteristic catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| FactorLibrary::from_panel_only_expressions("classic_risk", FORMULAS))
        .clone()
}
