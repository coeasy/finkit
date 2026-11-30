//! Amihud-style illiquidity signals over aligned daily market panels.
//!
//! The source measure is the average of `abs(daily_return) / dollar_volume`.
//! The 21- and 252-session windows exposed here are rolling implementation
//! choices; the paper itself reports annual averages over available trading
//! days.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

const FORMULAS: &[(&str, &str, FactorDirection)] = &[
    (
        "ILLIQ_21D",
        "AMIHUD(RETURNS, DOLLAR_VOLUME, 21)",
        FactorDirection::Neutral,
    ),
    (
        "ILLIQ_252D",
        "AMIHUD(RETURNS, DOLLAR_VOLUME, 252)",
        FactorDirection::Neutral,
    ),
];

/// Build the cached panel-only Amihud signal catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| FactorLibrary::from_panel_only_expressions("amihud", FORMULAS))
        .clone()
}
