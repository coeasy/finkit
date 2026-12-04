//! Point-in-time accounting characteristic proxies for classic fundamental
//! anomalies. The caller supplies statement fields already aligned to the
//! dates on which the information was public; this module does not infer
//! filing dates, restatements, or portfolio formation rules.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

const F_SCORE_EXPRESSION: &str = concat!(
    "IF(ISNA(ROA-ROA)+ISNA(PRIOR_ROA-PRIOR_ROA)+ISNA(CFO_TO_ASSETS-CFO_TO_ASSETS)+",
    "ISNA(LEVERAGE-LEVERAGE)+ISNA(PRIOR_LEVERAGE-PRIOR_LEVERAGE)+",
    "ISNA(CURRENT_RATIO-CURRENT_RATIO)+ISNA(PRIOR_CURRENT_RATIO-PRIOR_CURRENT_RATIO)+",
    "ISNA(SHARES_OUTSTANDING-SHARES_OUTSTANDING)+",
    "ISNA(PRIOR_SHARES_OUTSTANDING-PRIOR_SHARES_OUTSTANDING)+",
    "ISNA(GROSS_MARGIN-GROSS_MARGIN)+ISNA(PRIOR_GROSS_MARGIN-PRIOR_GROSS_MARGIN)+",
    "ISNA(ASSET_TURNOVER-ASSET_TURNOVER)+",
    "ISNA(PRIOR_ASSET_TURNOVER-PRIOR_ASSET_TURNOVER)>0,0/0,",
    "IF(ROA>0,1,0)+IF(CFO_TO_ASSETS>0,1,0)+IF(ROA>PRIOR_ROA,1,0)+",
    "IF(CFO_TO_ASSETS>ROA,1,0)+IF(LEVERAGE<PRIOR_LEVERAGE,1,0)+",
    "IF(CURRENT_RATIO>PRIOR_CURRENT_RATIO,1,0)+",
    "IF(SHARES_OUTSTANDING<=PRIOR_SHARES_OUTSTANDING,1,0)+",
    "IF(GROSS_MARGIN>PRIOR_GROSS_MARGIN,1,0)+",
    "IF(ASSET_TURNOVER>PRIOR_ASSET_TURNOVER,1,0))",
);

const FORMULAS: &[(&str, &str, FactorDirection)] = &[
    (
        "ACCRUALS_ROA",
        "(NET_INCOME-CASH_FLOW_OPERATIONS)/AVERAGE_TOTAL_ASSETS",
        FactorDirection::LowerBetter,
    ),
    (
        "GROSS_PROFITABILITY",
        "GROSS_PROFIT/TOTAL_ASSETS",
        FactorDirection::HigherBetter,
    ),
    (
        "ASSET_GROWTH",
        "TOTAL_ASSETS/PRIOR_TOTAL_ASSETS-1",
        FactorDirection::LowerBetter,
    ),
    (
        "SHARE_ISSUANCE_1Y",
        "SHARES_OUTSTANDING/PRIOR_SHARES_OUTSTANDING-1",
        FactorDirection::LowerBetter,
    ),
    ("F_SCORE", F_SCORE_EXPRESSION, FactorDirection::HigherBetter),
];

/// Build the cached point-in-time fundamental characteristic catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| FactorLibrary::from_panel_only_expressions("classic_fundamental", FORMULAS))
        .clone()
}
