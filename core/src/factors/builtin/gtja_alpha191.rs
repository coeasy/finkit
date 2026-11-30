//! Experimental GTJA Alpha191 catalog over aligned market-data panels.
//!
//! Formula sources and known transcription ambiguities are recorded in
//! `docs/gtja-alpha191.md`; redistribution status is recorded separately in
//! `docs/NOTICE-GTJA-ALPHA191.md`.

use crate::factors::builtin::FactorLibrary;
use crate::factors::{FactorDirection, FactorError};
use std::sync::OnceLock;

include!("gtja_alpha191_formulas.rs");

/// Number of formulas currently available in the public catalog.
pub const FORMULA_COUNT: usize = 185;
/// Number of entries in the source paper before the rights holdback.
pub const SOURCE_FORMULA_COUNT: usize = 191;

/// Build the cached panel-only catalog.
pub fn library() -> Result<FactorLibrary, FactorError> {
    static LIBRARY: OnceLock<Result<FactorLibrary, FactorError>> = OnceLock::new();
    LIBRARY.get_or_init(build_library).clone()
}

fn build_library() -> Result<FactorLibrary, FactorError> {
    let expressions: Vec<(&str, &str, FactorDirection)> = FORMULAS
        .iter()
        .map(|(name, expression)| (*name, *expression, FactorDirection::Neutral))
        .collect();
    FactorLibrary::from_panel_only_expressions("gtja_alpha191", &expressions)
}
