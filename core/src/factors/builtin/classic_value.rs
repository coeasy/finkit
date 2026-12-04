//! Point-in-time value characteristics expressed as per-security panel signals.
//!
//! The caller supplies accounting and market-cap fields already adjusted for
//! publication availability. These ratios are stock-level characteristics;
//! they do not reproduce the source papers' cross-sectional breakpoints,
//! portfolio weights, rebalance schedule, or returns.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

const FORMULAS: &[(&str, &str, FactorDirection)] = &[
    (
        "BOOK_TO_MARKET",
        "BOOK_EQUITY/MARKET_CAP",
        FactorDirection::HigherBetter,
    ),
    (
        "EARNINGS_TO_PRICE",
        "TRAILING_EARNINGS/MARKET_CAP",
        FactorDirection::HigherBetter,
    ),
    (
        "CASH_FLOW_TO_PRICE",
        "CASH_FLOW_OPERATIONS/MARKET_CAP",
        FactorDirection::HigherBetter,
    ),
    (
        "SALES_TO_PRICE",
        "TRAILING_REVENUE/MARKET_CAP",
        FactorDirection::HigherBetter,
    ),
    (
        "DIVIDEND_YIELD",
        "TRAILING_DIVIDENDS/MARKET_CAP",
        FactorDirection::HigherBetter,
    ),
];

/// Build the cached point-in-time value-characteristic catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| FactorLibrary::from_panel_only_expressions("classic_value", FORMULAS))
        .clone()
}
