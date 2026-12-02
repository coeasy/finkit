//! Daily-bar proxies for classic momentum, short reversal and 52-week-high
//! signals. These are per-security features; they do not construct or rebalance
//! the paper portfolios.
//!
//! The input panel must contain daily, split/dividend-adjusted `close` and
//! adjusted `high` series. Periods use 21 sessions per month and 252 per year.
//! Use monthly observations or a caller-owned catalog when reproducing a
//! different sampling and portfolio-formation convention.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

const FORMULAS: &[(&str, &str, FactorDirection)] = &[
    (
        "MOM_3_1",
        "REF(CLOSE, 21)/REF(CLOSE, 63)-1",
        FactorDirection::HigherBetter,
    ),
    (
        "MOM_6_1",
        "REF(CLOSE, 21)/REF(CLOSE, 126)-1",
        FactorDirection::HigherBetter,
    ),
    (
        "MOM_9_1",
        "REF(CLOSE, 21)/REF(CLOSE, 189)-1",
        FactorDirection::HigherBetter,
    ),
    (
        "MOM_12_1",
        "REF(CLOSE, 21)/REF(CLOSE, 252)-1",
        FactorDirection::HigherBetter,
    ),
    (
        "REVERSAL_1M",
        "REF(CLOSE, 1)/REF(CLOSE, 22)-1",
        FactorDirection::LowerBetter,
    ),
    (
        "HIGH_52W",
        "CLOSE/HHV(HIGH, 252)",
        FactorDirection::HigherBetter,
    ),
];

/// Build the cached daily-bar momentum/reversal/52-week-high catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| FactorLibrary::from_panel_only_expressions("classic_momentum", FORMULAS))
        .clone()
}
