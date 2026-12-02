//! Classic daily-bar liquidity proxies based on Amihud, Roll, and
//! Corwin–Schultz.
//!
//! These are explicitly labeled daily proxies. The Roll estimator is in
//! price units; Corwin–Schultz is a fraction, averaged over the requested
//! number of daily two-bar estimates. Neither creates paper portfolios or
//! replaces transaction-level spread data.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

const FORMULAS: &[(&str, &str, FactorDirection)] = &[
    (
        "ILLIQ_21D",
        "AMIHUD(RETURNS, DOLLAR_VOLUME, 21)",
        FactorDirection::LowerBetter,
    ),
    (
        "ILLIQ_252D",
        "AMIHUD(RETURNS, DOLLAR_VOLUME, 252)",
        FactorDirection::LowerBetter,
    ),
    (
        "ROLL_SPREAD_21D",
        "ROLL_SPREAD(CLOSE, 21)",
        FactorDirection::LowerBetter,
    ),
    (
        "ROLL_SPREAD_252D",
        "ROLL_SPREAD(CLOSE, 252)",
        FactorDirection::LowerBetter,
    ),
    (
        "CS_SPREAD_21D",
        "CORWIN_SCHULTZ(HIGH, LOW, 21)",
        FactorDirection::LowerBetter,
    ),
    (
        "CS_SPREAD_252D",
        "CORWIN_SCHULTZ(HIGH, LOW, 252)",
        FactorDirection::LowerBetter,
    ),
];

/// Build the cached daily-bar liquidity catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| FactorLibrary::from_panel_only_expressions("classic_liquidity", FORMULAS))
        .clone()
}
