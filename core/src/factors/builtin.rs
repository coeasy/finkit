//! Shipped factor libraries, defined as expressions and compiled to plans.
//!
//! # Why expressions
//!
//! A factor library is a *specification*, and the specification that matters is
//! the one a reader can check. Alpha158's definition is 158 expression strings
//! published by Qlib; the module that implements it therefore holds those same
//! 158 strings, in Qlib's order, with Qlib's `+1e-12` guards and Qlib's
//! `Ref($close, 1)` spellings. Each one is parsed into a [`FactorGraph`] and
//! compiled once, so nothing about the arithmetic is re-stated in Rust and
//! nothing can drift from the reference by transcription.
//!
//! # Why the compile happens once
//!
//! [`CompiledFactor`] owns a [`FactorGraphPlan`], built when the library is
//! constructed. Evaluating a factor afterwards runs the plan directly: no
//! lexing, parsing, lowering, topological sort or register allocation is
//! repeated. That is the M0-3 acceptance criterion "第二次求值 0 解析开销", and it
//! is what [`CompiledFactor::plan`] exposes for a benchmark to demonstrate
//! rather than assert.
//!
//! The compiled plan is also what makes the factor runnable at all on the
//! production carrier: `FactorGraphPlan::execute` drives the unified executor,
//! which never silently falls back to the interpreter.
//!
//! # The dependency contract
//!
//! A factor's dependencies are the external series its expression reads. They
//! are resolved case-insensitively against the caller's [`FactorInputs`], and
//! the five OHLCV names bind to the context's own fields; anything else (the
//! `vwap` Alpha158's price block needs) is carried as a formula variable.

pub mod alpha158;
pub mod amihud;
pub mod classic_fundamental;
pub mod classic_liquidity;
pub mod classic_momentum;
pub mod classic_risk;
pub mod classic_value;
pub mod gtja_alpha191;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use ndarray::Array1;

use crate::factor_graph::{FactorGraph, FactorGraphError, FactorGraphPlan};
use crate::factors::panel::{FactorPanel, FactorPanelResult};
use crate::factors::{
    FactorDefinition, FactorDirection, FactorError, FactorInputs, FactorKind, FactorRegistry,
    FactorResult,
};
use crate::formula::{
    parse_formula, unified_formula_executor, AstNode, FormulaContext, FormulaHotPlan,
};

/// The built-in libraries, by the name [`factor_library`] accepts.
///
/// Kept as a single table so `factor_library`, the name list and the tests all
/// read from one place; a library that is not in here does not exist.
pub const LIBRARY_NAMES: &[&str] = &[
    "alpha158",
    "amihud",
    "classic_fundamental",
    "classic_liquidity",
    "classic_momentum",
    "classic_risk",
    "classic_value",
    "gtja_alpha191",
];

/// A factor whose arithmetic is a compiled [`FactorGraphPlan`].
///
/// The plan is built once, at library construction. Evaluating the factor only
/// binds inputs and runs it.
pub struct CompiledFactor {
    name: String,
    /// The expression this factor was compiled from, kept verbatim so the
    /// library can be audited against its reference without re-deriving it.
    expression: String,
    /// External series the plan binds, canonical (upper-case) names.
    dependencies: Vec<String>,
    direction: FactorDirection,
    plan: FactorGraphPlan,
}

impl CompiledFactor {
    /// Compile one expression into a factor.
    ///
    /// # Errors
    ///
    /// Propagates [`FactorGraph::from_expression`]'s errors, plus
    /// [`FactorGraphError::UnknownPrimary`] in the degenerate case of an
    /// expression that declares no node at all (a bare variable reference).
    pub fn compile(
        name: impl Into<String>,
        expression: impl Into<String>,
        direction: FactorDirection,
    ) -> Result<Self, FactorGraphError> {
        let name = name.into();
        let expression = expression.into();
        let graph = FactorGraph::from_expression(&expression)?;
        let primary = graph
            .expression_primary()
            .ok_or_else(|| FactorGraphError::UnknownPrimary {
                id: expression.clone(),
            })?
            .to_string();
        let dependencies = graph.used_inputs();
        let plan = graph.build(&primary)?;
        Ok(Self {
            name,
            expression,
            dependencies,
            direction,
            plan,
        })
    }

    /// Factor name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The expression this factor compiles from.
    #[must_use]
    pub fn expression(&self) -> &str {
        &self.expression
    }

    /// External series this factor reads.
    #[must_use]
    pub fn dependencies(&self) -> &[String] {
        &self.dependencies
    }

    /// Preferred ranking direction.
    #[must_use]
    pub const fn direction(&self) -> FactorDirection {
        self.direction
    }

    /// The compiled plan, for a benchmark that wants to show it is reused.
    #[must_use]
    pub const fn plan(&self) -> &FactorGraphPlan {
        &self.plan
    }

    /// Evaluate against a prepared formula context.
    ///
    /// This is the zero-copy entry point: the plan reads the context's series
    /// in place.
    ///
    /// # Errors
    ///
    /// [`FactorGraphError::MissingInput`] if the context lacks a series the plan
    /// binds, and [`FactorGraphError::Execution`] if the plan fails.
    pub fn evaluate(&self, ctx: &FormulaContext) -> Result<Vec<f64>, FactorGraphError> {
        self.plan.execute_node(ctx, self.plan.primary())
    }

    /// Adapter for the [`FactorRegistry`] callback ABI.
    ///
    /// Builds a borrowing [`FormulaContext`] over the inputs, so the only copy
    /// is for a non-OHLCV series such as `vwap`.
    fn evaluate_inputs(&self, inputs: &FactorInputs<'_>) -> FactorResult<Vec<f64>> {
        let context = self.context(inputs)?;
        self.evaluate(&context)
            .map_err(|error| FactorError::Compute(format!("{}: {error}", self.name)))
    }

    /// Bind `inputs` into a formula context the plan can read.
    fn context(&self, inputs: &FactorInputs<'_>) -> FactorResult<FormulaContext> {
        const NONE: &[f64] = &[];
        let (mut open, mut high, mut low, mut close, mut volume) = (NONE, NONE, NONE, NONE, NONE);
        let mut variables: Vec<(String, Vec<f64>)> = Vec::new();

        for dependency in &self.dependencies {
            let values = resolve(inputs, dependency)?;
            // The plan's expressions are canonical upper-case (`MA(CLOSE, 20)`),
            // so every slot must be bound under its canonical spelling however
            // the caller spelled it.
            match dependency.to_ascii_uppercase().as_str() {
                "OPEN" => open = values,
                "HIGH" => high = values,
                "LOW" => low = values,
                "CLOSE" => close = values,
                "VOLUME" => volume = values,
                _ => variables.push((dependency.to_ascii_uppercase(), values.to_vec())),
            }
        }

        let mut context = FormulaContext::from_borrowed_ohlcv(open, high, low, close, volume, None);
        for (name, values) in variables {
            context.set_variable(name, Array1::from_vec(values));
        }
        Ok(context)
    }

    /// A [`FactorDefinition`] that runs this compiled plan.
    ///
    /// Takes the shared handle rather than `&self` so the definition can keep
    /// the same [`CompiledFactor`] alive instead of cloning it: a
    /// `FactorGraphPlan` is not `Clone`, and rebuilding it here would recompile
    /// the graph that the whole design exists to compile once.
    fn definition(factor: &Arc<CompiledFactor>) -> FactorDefinition {
        let shared = Arc::clone(factor);
        let name = shared.name.clone();
        // Declared **lower-case**, which is the convention the shipped demo
        // factors already set (`momentum_5` declares `["close"]`) and therefore
        // the spelling a caller writes. This is not cosmetic: the engine
        // validates every dependency with an exact-match `raw_get` *before*
        // computing (`FactorEngine::evaluate_inner`), so a definition declaring
        // `CLOSE` is rejected outright for a caller holding `close` — the
        // fallback inside [`resolve`] never gets a chance to run. Canonicalising
        // happens in [`CompiledFactor::context`], where the plan needs it.
        let dependencies: Vec<String> = shared
            .dependencies
            .iter()
            .map(|dependency| dependency.to_ascii_lowercase())
            .collect();
        let direction = shared.direction;
        let compute = Arc::new(move |inputs: &FactorInputs<'_>| shared.evaluate_inputs(inputs))
            as crate::factors::FactorFn;
        FactorDefinition::new(
            name,
            dependencies,
            FactorKind::TimeSeries,
            direction,
            compute,
        )
    }
}

impl fmt::Debug for CompiledFactor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompiledFactor")
            .field("name", &self.name)
            .field("expression", &self.expression)
            .field("dependencies", &self.dependencies)
            .field("direction", &self.direction)
            .finish_non_exhaustive()
    }
}

/// Resolve one dependency under any of the three plausible spellings.
///
/// `FactorInputs::get` is an exact-match lookup, while the formula context
/// classifies OHLCV names case-insensitively and the library's own expressions
/// are canonical upper-case. A caller may reasonably hold any of `close`,
/// `CLOSE` or `Close`, and the compiled plan only understands the canonical
/// form, so the binding step accepts all three rather than forcing the caller to
/// know which spelling this module happens to use internally.
///
/// The three probes are ordered so the common case costs one lookup: the
/// declared spelling first (which is what the engine already validated), then
/// the other two.
fn resolve<'a>(inputs: &'a FactorInputs<'_>, name: &str) -> FactorResult<&'a [f64]> {
    inputs
        .get(name)
        .or_else(|_| inputs.get(&name.to_ascii_lowercase()))
        .or_else(|_| inputs.get(&name.to_ascii_uppercase()))
        .map_err(|_| FactorError::MissingInput(name.to_string()))
}

fn normalize_factor_slices<'a>(
    inputs: &[(&str, &'a [f64])],
) -> FactorResult<BTreeMap<String, &'a [f64]>> {
    let mut series = BTreeMap::new();
    for (name, values) in inputs {
        let key = name.to_ascii_uppercase();
        if series.insert(key.clone(), *values).is_some() {
            return Err(FactorError::InvalidParameter(format!(
                "duplicate factor input `{name}`"
            )));
        }
    }
    Ok(series)
}

fn aligned_factor_rows(series: &BTreeMap<String, &[f64]>) -> FactorResult<usize> {
    let mut expected = None;
    for (name, values) in series {
        match expected {
            Some(rows) if rows != values.len() => {
                return Err(FactorError::LengthMismatch {
                    name: name.to_ascii_lowercase(),
                    expected: rows,
                    actual: values.len(),
                });
            }
            None => expected = Some(values.len()),
            _ => {}
        }
    }
    Ok(expected.unwrap_or(0))
}

fn factor_context_from_slices(series: &BTreeMap<String, &[f64]>, rows: usize) -> FormulaContext {
    let slot = |name: &str| series.get(name).copied().unwrap_or(&[]);
    let mut context = FormulaContext::from_borrowed_ohlcv_with_len(
        slot("OPEN"),
        slot("HIGH"),
        slot("LOW"),
        slot("CLOSE"),
        slot("VOLUME"),
        None,
        rows,
    );
    for (name, values) in series {
        if !matches!(name.as_str(), "OPEN" | "HIGH" | "LOW" | "CLOSE" | "VOLUME") {
            context.set_variable(name.clone(), Array1::from_vec(values.to_vec()));
        }
    }
    context
}

/// A named factor catalog with compiled single-series factors and optional
/// pre-parsed panel formulas.
#[derive(Clone)]
pub struct FactorLibrary {
    name: String,
    factors: BTreeMap<String, Arc<CompiledFactor>>,
    /// Public catalog entries. This includes panel formulas which intentionally
    /// do not have a misleading one-dimensional compiled plan.
    metadata: BTreeMap<String, FactorMetadata>,
    /// Parsed panel formulas are retained so repeated evaluation does not pay
    /// lexer/parser costs.
    panel_asts: BTreeMap<String, Arc<AstNode>>,
    /// Bounded multi-output plans share repeated work without pinning every
    /// intermediate from a large library in one execution arena.
    batch: Vec<Arc<FactorBatchPlan>>,
}

/// Public information for one library entry, including panel-only formulas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorMetadata {
    /// Stable factor name.
    pub name: String,
    /// Formula source as registered in the library.
    pub expression: String,
    /// Canonical upper-case external input names, including derived fields
    /// such as `ADV20` and `RETURNS`.
    pub dependencies: Vec<String>,
    /// Preferred ranking direction.
    pub direction: FactorDirection,
    /// Whether this catalog entry must use the public panel evaluator.
    pub requires_panel: bool,
}

#[derive(Clone)]
struct FactorBatchPlan {
    plan: FormulaHotPlan,
    /// Factor name at each retained executor output slot.
    names_by_output: Vec<String>,
}

impl FactorLibrary {
    /// Build a catalog whose entries all use aligned time-by-symbol panels.
    ///
    /// This keeps cross-sectional ranking and panel-only derived inputs out of
    /// the one-dimensional registry while exposing every entry through
    /// `evaluate_panel` and `evaluate_all_panel`.
    pub(crate) fn from_panel_only_expressions(
        name: impl Into<String>,
        expressions: &[(&str, &str, FactorDirection)],
    ) -> FactorResult<Self> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(FactorError::InvalidParameter(
                "factor library name must not be empty".to_string(),
            ));
        }
        if expressions.is_empty() {
            return Err(FactorError::InvalidParameter(
                "factor library must contain at least one expression".to_string(),
            ));
        }
        let mut library = Self {
            name,
            factors: BTreeMap::new(),
            metadata: BTreeMap::new(),
            panel_asts: BTreeMap::new(),
            batch: Vec::new(),
        }
        .with_panel_expressions(expressions)?;
        for metadata in library.metadata.values_mut() {
            metadata.requires_panel = true;
        }
        Ok(library)
    }

    /// Build a library from `(name, expression, direction)` triples.
    ///
    /// # Errors
    ///
    /// [`FactorError::DuplicateFactor`] for a repeated name, and
    /// [`FactorError::Compute`] if an expression fails to compile — the message
    /// carries the underlying graph error, because a library that silently
    /// dropped an uncompilable factor would under-report its own size.
    pub fn from_expressions(
        name: &'static str,
        expressions: &[(&str, &str, FactorDirection)],
    ) -> FactorResult<Self> {
        Self::from_named_expressions(name, expressions)
    }

    /// Build a caller-owned library from `(name, expression, direction)` triples.
    ///
    /// This constructor does not register or ship the supplied expressions; it
    /// compiles only the definitions provided by the caller. Names are owned so
    /// applications can load a private or separately licensed factor manifest.
    ///
    /// # Errors
    ///
    /// [`FactorError::DuplicateFactor`] for a repeated factor name, or
    /// [`FactorError::Compute`] if any expression fails to compile.
    pub fn from_named_expressions(
        name: impl Into<String>,
        expressions: &[(&str, &str, FactorDirection)],
    ) -> FactorResult<Self> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(FactorError::InvalidParameter(
                "factor library name must not be empty".to_string(),
            ));
        }
        if expressions.is_empty() {
            return Err(FactorError::InvalidParameter(
                "factor library must contain at least one expression".to_string(),
            ));
        }
        let mut factors = BTreeMap::new();
        let mut metadata = BTreeMap::new();
        for (factor_name, expression, direction) in expressions {
            let compiled = CompiledFactor::compile(*factor_name, *expression, *direction)
                .map_err(|error| FactorError::Compute(format!("{name}/{factor_name}: {error}")))?;
            metadata.insert(
                (*factor_name).to_string(),
                FactorMetadata {
                    name: (*factor_name).to_string(),
                    expression: (*expression).to_string(),
                    dependencies: compiled.dependencies().to_vec(),
                    direction: *direction,
                    requires_panel: false,
                },
            );
            let previous = factors.insert((*factor_name).to_string(), Arc::new(compiled));
            if previous.is_some() {
                return Err(FactorError::DuplicateFactor((*factor_name).to_string()));
            }
        }
        let batch = compile_factor_batch_plans(&name, expressions, &factors)
            .unwrap_or_default()
            .into_iter()
            .map(Arc::new)
            .collect();
        Ok(Self {
            name,
            factors,
            metadata,
            panel_asts: BTreeMap::new(),
            batch,
        })
    }

    /// Add formulas that are evaluated with the two-axis panel semantics.
    ///
    /// Cross-sectional rank and group neutralization cannot be represented by
    /// a one-dimensional factor plan. These entries therefore stay out of
    /// `get()`/`evaluate()` while remaining visible through the full catalog and
    /// available through `evaluate_panel()`.
    pub(crate) fn with_panel_expressions(
        mut self,
        expressions: &[(&str, &str, FactorDirection)],
    ) -> FactorResult<Self> {
        let mut seen = std::collections::BTreeSet::new();
        for (factor_name, expression, direction) in expressions {
            if !seen.insert(*factor_name) {
                return Err(FactorError::DuplicateFactor((*factor_name).to_string()));
            }
            let ast = parse_formula(expression).map_err(|error| {
                FactorError::Compute(format!(
                    "{}/{factor_name}: formula parse failed: {error}",
                    self.name
                ))
            })?;
            let mut dependencies = std::collections::BTreeSet::new();
            let mut requires_panel = false;
            collect_panel_metadata(&ast, &mut dependencies, &mut requires_panel);
            // Some formulas are time-series-only but are currently registered
            // only as cached panel ASTs. Keep the public capability lists
            // exhaustive: if there is no compiled one-series plan, callers
            // must use the panel entry point regardless of the formula's math.
            requires_panel |= !self.factors.contains_key(*factor_name);
            let metadata = FactorMetadata {
                name: (*factor_name).to_string(),
                expression: (*expression).to_string(),
                dependencies: dependencies.into_iter().collect(),
                direction: *direction,
                requires_panel,
            };
            self.metadata.insert((*factor_name).to_string(), metadata);
            self.panel_asts
                .insert((*factor_name).to_string(), Arc::new(ast));
        }
        Ok(self)
    }

    /// Library name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Number of factors.
    #[must_use]
    pub fn len(&self) -> usize {
        self.metadata.len()
    }

    /// Whether the library holds no factors.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.metadata.is_empty()
    }

    /// Factor names in ascending order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.metadata.keys().map(String::as_str)
    }

    /// Whether the catalog contains `name`.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.metadata.contains_key(name)
    }

    /// Metadata for one catalog entry, including panel-only entries.
    #[must_use]
    pub fn describe(&self, name: &str) -> Option<&FactorMetadata> {
        self.metadata.get(name)
    }

    /// Names that have a one-dimensional compiled plan.
    pub fn single_series_names(&self) -> impl Iterator<Item = &str> {
        self.factors.keys().map(String::as_str)
    }

    /// Names that currently require the panel evaluation API.
    pub fn panel_only_names(&self) -> impl Iterator<Item = &str> {
        self.metadata
            .iter()
            .filter(|(_, metadata)| metadata.requires_panel)
            .map(|(name, _)| name.as_str())
    }

    /// Look up a factor with a one-dimensional compiled plan.
    ///
    /// Panel-only catalog entries are available through [`Self::describe`] and
    /// [`Self::evaluate_panel`] but intentionally return `None` here.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Arc<CompiledFactor>> {
        self.factors.get(name)
    }

    /// Iterate over factors that have a one-dimensional compiled plan.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Arc<CompiledFactor>)> {
        self.factors
            .iter()
            .map(|(name, factor)| (name.as_str(), factor))
    }

    /// Evaluate one factor against a prepared context.
    ///
    /// # Errors
    ///
    /// [`FactorError::UnknownFactor`] if `name` is not in this library.
    pub fn evaluate(&self, name: &str, ctx: &FormulaContext) -> FactorResult<Vec<f64>> {
        if self
            .metadata
            .get(name)
            .is_some_and(|metadata| metadata.requires_panel)
        {
            return Err(FactorError::Compute(format!(
                "{name} requires evaluate_panel for its registered execution path"
            )));
        }
        let factor = self
            .factors
            .get(name)
            .ok_or_else(|| FactorError::UnknownFactor(name.to_string()))?;
        factor
            .evaluate(ctx)
            .map_err(|error| FactorError::Compute(format!("{}: {error}", factor.name())))
    }

    /// Evaluate one factor from named borrowed series without copying its
    /// OHLCV inputs into an owned formula context.
    ///
    /// Non-OHLCV variables are copied once because the formula context stores
    /// those optional variables as owned arrays.
    pub fn evaluate_slices(&self, name: &str, inputs: &[(&str, &[f64])]) -> FactorResult<Vec<f64>> {
        if self
            .metadata
            .get(name)
            .is_some_and(|metadata| metadata.requires_panel)
        {
            return Err(FactorError::Compute(format!(
                "{name} requires evaluate_panel for its registered execution path"
            )));
        }
        let factor = self
            .factors
            .get(name)
            .ok_or_else(|| FactorError::UnknownFactor(name.to_string()))?;
        let series = normalize_factor_slices(inputs)?;
        if let Some(missing) = factor
            .dependencies()
            .iter()
            .map(|dependency| dependency.to_ascii_uppercase())
            .find(|dependency| !series.contains_key(dependency))
        {
            return Err(FactorError::MissingInput(missing));
        }
        let rows = aligned_factor_rows(&series)?;
        if rows == 0 {
            return Err(FactorError::InvalidParameter(
                "factor inputs must contain at least one row".to_string(),
            ));
        }
        let context = factor_context_from_slices(&series, rows);
        factor
            .evaluate(&context)
            .map_err(|error| FactorError::Compute(format!("{}: {error}", factor.name())))
    }

    /// Inputs missing from each single-series factor, without evaluating it.
    ///
    /// Panel-only factors are excluded because they require `evaluate_panel`.
    /// Names are matched case-insensitively. The returned map is empty when all
    /// single-series factors can be evaluated from the supplied field names.
    #[must_use]
    pub fn missing_series_inputs(&self, supplied: &[&str]) -> BTreeMap<String, Vec<String>> {
        let supplied: BTreeSet<String> = supplied
            .iter()
            .map(|name| name.to_ascii_uppercase())
            .collect();
        self.metadata
            .iter()
            .filter(|(_, metadata)| !metadata.requires_panel)
            .filter_map(|(factor_name, metadata)| {
                let missing: Vec<String> = metadata
                    .dependencies
                    .iter()
                    .filter(|dependency| !supplied.contains(*dependency))
                    .map(|dependency| dependency.to_ascii_lowercase())
                    .collect();
                (!missing.is_empty()).then(|| (factor_name.clone(), missing))
            })
            .collect()
    }

    /// Evaluate every single-series factor in this library.
    ///
    /// Unlike [`Self::evaluate_available_slices`], this method is strict: if
    /// any single-series factor lacks an input, evaluation fails with the full
    /// factor-to-input report instead of returning a partial result map.
    pub fn evaluate_all_slices(
        &self,
        inputs: &[(&str, &[f64])],
    ) -> FactorResult<BTreeMap<String, Vec<f64>>> {
        let series = normalize_factor_slices(inputs)?;
        let has_missing = self
            .metadata
            .values()
            .filter(|metadata| !metadata.requires_panel)
            .any(|metadata| {
                metadata
                    .dependencies
                    .iter()
                    .any(|dependency| !series.contains_key(dependency))
            });
        if has_missing {
            let supplied: Vec<&str> = series.keys().map(String::as_str).collect();
            let missing = self.missing_series_inputs(&supplied);
            let detail = missing
                .iter()
                .map(|(factor, fields)| format!("{factor}: {}", fields.join(", ")))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(FactorError::Compute(format!(
                "{} cannot evaluate all single-series factors; missing inputs by factor: {detail}",
                self.name
            )));
        }
        self.evaluate_available_normalized(series)
    }

    /// Evaluate only single-series factors whose dependencies appear in the
    /// supplied named series. Use [`Self::missing_series_inputs`] to inspect
    /// which factors were omitted. OHLCV inputs are borrowed and one formula
    /// context is reused for the complete available-factor sweep.
    pub fn evaluate_available_slices(
        &self,
        inputs: &[(&str, &[f64])],
    ) -> FactorResult<BTreeMap<String, Vec<f64>>> {
        self.evaluate_available_normalized(normalize_factor_slices(inputs)?)
    }

    fn evaluate_available_normalized(
        &self,
        series: BTreeMap<String, &[f64]>,
    ) -> FactorResult<BTreeMap<String, Vec<f64>>> {
        let names: Vec<&String> = self
            .factors
            .iter()
            .filter(|(_, factor)| {
                !self
                    .metadata
                    .get(factor.name())
                    .is_some_and(|metadata| metadata.requires_panel)
                    && factor
                        .dependencies()
                        .iter()
                        .map(|dependency| dependency.to_ascii_uppercase())
                        .all(|dependency| series.contains_key(&dependency))
            })
            .map(|(name, _)| name)
            .collect();
        if names.is_empty() {
            return Ok(BTreeMap::new());
        }
        let rows = aligned_factor_rows(&series)?;
        if rows == 0 {
            return Err(FactorError::InvalidParameter(
                "factor inputs must contain at least one row".to_string(),
            ));
        }
        if let Some(output) = self.evaluate_batch_if_complete(&series)? {
            return Ok(output);
        }
        let context = factor_context_from_slices(&series, rows);
        let mut output = BTreeMap::new();
        for name in names {
            output.insert(name.clone(), self.evaluate(name, &context)?);
        }
        Ok(output)
    }

    fn evaluate_batch_if_complete(
        &self,
        series: &BTreeMap<String, &[f64]>,
    ) -> FactorResult<Option<BTreeMap<String, Vec<f64>>>> {
        if self.batch.is_empty() {
            return Ok(None);
        }
        if self.batch.iter().any(|batch| {
            batch
                .plan
                .input_bindings()
                .iter()
                .any(|binding| !series.contains_key(&binding.name().to_ascii_uppercase()))
        }) {
            return Ok(None);
        }

        let mut merged = BTreeMap::new();
        for batch in &self.batch {
            let mut slots: Vec<Option<&[f64]>> = vec![None; batch.plan.hot().input_layout().len()];
            for binding in batch.plan.input_bindings() {
                let name = binding.name().to_ascii_uppercase();
                let values = series
                    .get(&name)
                    .copied()
                    .ok_or_else(|| FactorError::MissingInput(name.clone()))?;
                slots[binding.slot().0] = Some(values);
            }
            let inputs: Vec<&[f64]> = slots
                .into_iter()
                .enumerate()
                .map(|(index, slot)| {
                    slot.ok_or_else(|| {
                        FactorError::Compute(format!("batch input slot {index} unbound"))
                    })
                })
                .collect::<FactorResult<_>>()?;

            let mut executor = unified_formula_executor(&batch.plan);
            let values = executor
                .execute(&inputs)
                .map_err(|error| FactorError::Compute(format!("{}: {error}", self.name)))?
                .values;
            if values.len() != batch.names_by_output.len() {
                return Err(FactorError::Compute(format!(
                    "{} batch plan retained {} outputs; expected {}",
                    self.name,
                    values.len(),
                    batch.names_by_output.len()
                )));
            }
            merged.extend(batch.names_by_output.iter().cloned().zip(values));
        }
        Ok(Some(merged))
    }

    /// Evaluate one library factor over a `time × symbols` panel.
    ///
    /// Ordinary rolling operators execute down each symbol column; explicit
    /// cross-sectional operators execute across each timestamp. Built-in panel
    /// formulas reuse their cached AST and preserve their result axes.
    pub fn evaluate_panel(
        &self,
        name: &str,
        panel: &FactorPanel<'_>,
    ) -> FactorResult<FactorPanelResult> {
        let metadata = self
            .metadata
            .get(name)
            .ok_or_else(|| FactorError::UnknownFactor(name.to_string()))?;
        let result = if let Some(ast) = self.panel_asts.get(name) {
            panel.evaluate_ast(ast)
        } else {
            panel.evaluate(&metadata.expression)
        };
        result.map_err(|error| match error {
            FactorError::Compute(message) => {
                FactorError::Compute(format!("{}: {message}", metadata.name))
            }
            other => other,
        })
    }

    /// Evaluate every catalog formula over the supplied panel.
    ///
    /// The caller must provide all required fields. Missing-field errors are
    /// retained as errors instead of silently being converted to NaN output.
    pub fn evaluate_all_panel(
        &self,
        panel: &FactorPanel<'_>,
    ) -> FactorResult<BTreeMap<String, FactorPanelResult>> {
        let mut output = BTreeMap::new();
        for name in self.metadata.keys() {
            let values = self.evaluate_panel(name, panel)?;
            output.insert(name.clone(), values);
        }
        Ok(output)
    }

    /// A [`FactorRegistry`] holding factors with one-dimensional plans.
    ///
    /// The definitions share the library's already-compiled plans, so registering
    /// a 158-factor library does not recompile 158 graphs.
    ///
    /// # Panics
    ///
    /// If two factors in the library share a name. [`FactorLibrary::from_expressions`]
    /// already rejects duplicates at construction, so reaching this means the
    /// library's own table was mutated inconsistently — a crate defect, not a
    /// caller error.
    #[must_use]
    pub fn registry(&self) -> FactorRegistry {
        let mut registry = FactorRegistry::new();
        for factor in self.factors.values() {
            registry
                .register(CompiledFactor::definition(factor))
                .expect("library factor names are unique");
        }
        registry
    }
}

fn collect_panel_metadata(
    node: &AstNode,
    dependencies: &mut std::collections::BTreeSet<String>,
    requires_panel: &mut bool,
) {
    match node {
        AstNode::Variable(name) => {
            let name = name.to_ascii_uppercase();
            if name.starts_with("INDCLASS.") {
                *requires_panel = true;
            }
            if name.starts_with("ADV") || name == "CAP" {
                *requires_panel = true;
            }
            dependencies.insert(name);
        }
        AstNode::BinaryOp { left, right, .. }
        | AstNode::IndexAccess {
            array: left,
            index: right,
        } => {
            collect_panel_metadata(left, dependencies, requires_panel);
            collect_panel_metadata(right, dependencies, requires_panel);
        }
        AstNode::UnaryOp { expr, .. }
        | AstNode::Assignment { expr, .. }
        | AstNode::CompoundAssignment { expr, .. }
        | AstNode::Output { expr, .. } => {
            collect_panel_metadata(expr, dependencies, requires_panel)
        }
        AstNode::FunctionCall { name, args } => {
            if matches!(
                name.to_ascii_uppercase().as_str(),
                "RANK" | "CS_RANK" | "SCALE" | "CS_SCALE" | "INDNEUTRALIZE" | "CS_INDNEUTRALIZE"
            ) {
                *requires_panel = true;
            }
            for arg in args {
                collect_panel_metadata(arg, dependencies, requires_panel);
            }
        }
        AstNode::Statements(statements)
        | AstNode::DrawGeneric {
            args: statements, ..
        } => {
            for statement in statements {
                collect_panel_metadata(statement, dependencies, requires_panel);
            }
        }
        AstNode::IfThenElse {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_panel_metadata(cond, dependencies, requires_panel);
            collect_panel_metadata(then_branch, dependencies, requires_panel);
            collect_panel_metadata(else_branch, dependencies, requires_panel);
        }
        AstNode::DrawText { cond, price, .. } => {
            collect_panel_metadata(cond, dependencies, requires_panel);
            collect_panel_metadata(price, dependencies, requires_panel);
        }
        AstNode::DrawIcon {
            cond, price, icon, ..
        } => {
            collect_panel_metadata(cond, dependencies, requires_panel);
            collect_panel_metadata(price, dependencies, requires_panel);
            collect_panel_metadata(icon, dependencies, requires_panel);
        }
        AstNode::StickLine {
            cond,
            price1,
            price2,
            width,
            ..
        } => {
            collect_panel_metadata(cond, dependencies, requires_panel);
            collect_panel_metadata(price1, dependencies, requires_panel);
            collect_panel_metadata(price2, dependencies, requires_panel);
            collect_panel_metadata(width, dependencies, requires_panel);
        }
        AstNode::ForLoop {
            start, end, body, ..
        } => {
            collect_panel_metadata(start, dependencies, requires_panel);
            collect_panel_metadata(end, dependencies, requires_panel);
            for statement in body {
                collect_panel_metadata(statement, dependencies, requires_panel);
            }
        }
        AstNode::WhileLoop { cond, body } => {
            collect_panel_metadata(cond, dependencies, requires_panel);
            for statement in body {
                collect_panel_metadata(statement, dependencies, requires_panel);
            }
        }
        AstNode::Number(_) | AstNode::StringLit(_) | AstNode::ParamDecl { .. } => {}
    }
}

/// Build one cross-factor plan when every entry is a pure value expression.
/// Unsupported statement forms simply keep the established per-factor path.
fn compile_factor_batch_plans(
    library_name: &str,
    expressions: &[(&str, &str, FactorDirection)],
    factors: &BTreeMap<String, Arc<CompiledFactor>>,
) -> Option<Vec<FactorBatchPlan>> {
    if expressions.is_empty() {
        return None;
    }

    let groups = if library_name.eq_ignore_ascii_case("alpha158") {
        let windows = [5usize, 10, 20, 30, 60];
        let mut groups = Vec::with_capacity(windows.len() + 1);
        for window in windows {
            let suffix = window.to_string();
            let group: Vec<_> = expressions
                .iter()
                .copied()
                .filter(|(name, _, _)| name.ends_with(&suffix))
                .collect();
            if !group.is_empty() {
                groups.push(group);
            }
        }
        let base: Vec<_> = expressions
            .iter()
            .copied()
            .filter(|(name, _, _)| {
                !windows
                    .iter()
                    .any(|window| name.ends_with(&window.to_string()))
            })
            .collect();
        if !base.is_empty() {
            groups.push(base);
        }
        groups
    } else {
        expressions.chunks(32).map(|group| group.to_vec()).collect()
    };

    groups
        .iter()
        .map(|group| compile_factor_batch_plan(group, factors))
        .collect()
}

fn compile_factor_batch_plan(
    expressions: &[(&str, &str, FactorDirection)],
    factors: &BTreeMap<String, Arc<CompiledFactor>>,
) -> Option<FactorBatchPlan> {
    if expressions.is_empty() {
        return None;
    }

    let dependencies: std::collections::BTreeSet<String> = factors
        .values()
        .flat_map(|factor| factor.dependencies().iter())
        .map(|name| name.to_ascii_uppercase())
        .collect();
    let mut prefix = "__FINKIT_BATCH_FACTOR_".to_string();
    while (0..expressions.len()).any(|index| dependencies.contains(&format!("{prefix}{index}"))) {
        prefix.push('_');
    }

    let mut internal_names = Vec::with_capacity(expressions.len());
    let mut statements = Vec::with_capacity(expressions.len());
    for (index, (_, expression, _)) in expressions.iter().enumerate() {
        let parsed = parse_formula(expression).ok()?;
        if !batch_safe_expression(&parsed) {
            return None;
        }
        let name = format!("{prefix}{index}");
        internal_names.push(name.clone());
        statements.push(AstNode::Assignment {
            name,
            expr: Box::new(parsed),
        });
    }

    let plan = FormulaHotPlan::compile(&AstNode::Statements(statements)).ok()?;
    if plan.variables().len() != expressions.len() {
        return None;
    }
    let indexes: BTreeMap<&str, usize> = plan
        .variables()
        .iter()
        .map(|variable| (variable.name(), variable.output_index()))
        .collect();
    let mut names_by_output = vec![String::new(); expressions.len()];
    let mut assigned = vec![false; expressions.len()];
    for ((factor_name, _, _), internal_name) in expressions.iter().zip(&internal_names) {
        let output = *indexes.get(internal_name.as_str())?;
        if output >= names_by_output.len() || assigned[output] {
            return None;
        }
        names_by_output[output] = (*factor_name).to_string();
        assigned[output] = true;
    }
    if assigned.iter().any(|present| !present) {
        return None;
    }

    Some(FactorBatchPlan {
        plan,
        names_by_output,
    })
}

fn batch_safe_expression(node: &AstNode) -> bool {
    match node {
        AstNode::Number(_) | AstNode::Variable(_) => true,
        AstNode::BinaryOp { left, right, .. } => {
            batch_safe_expression(left) && batch_safe_expression(right)
        }
        AstNode::UnaryOp { expr, .. } => batch_safe_expression(expr),
        AstNode::FunctionCall { args, .. } => args.iter().all(batch_safe_expression),
        AstNode::IndexAccess { array, index } => {
            batch_safe_expression(array) && batch_safe_expression(index)
        }
        _ => false,
    }
}

impl fmt::Debug for FactorLibrary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FactorLibrary")
            .field("name", &self.name)
            .field("factors", &self.factors.len())
            .finish()
    }
}

/// Build a built-in factor library by name.
///
/// ```
/// use finkit::factors::builtin::factor_library;
///
/// let library = factor_library("alpha158").unwrap();
/// assert_eq!(library.len(), 158);
/// assert!(library.get("MA20").is_some());
/// ```
///
/// # Errors
///
/// [`FactorError::UnknownLibrary`] if `name` is not one of [`LIBRARY_NAMES`],
/// and [`FactorError::Compute`] if a factor fails to compile — which would be a
/// bug in the library, not in the caller, and is surfaced rather than swallowed.
pub fn factor_library(name: &str) -> FactorResult<FactorLibrary> {
    match name {
        "alpha158" => alpha158::library(),
        "amihud" => amihud::library(),
        "classic_fundamental" => classic_fundamental::library(),
        "classic_liquidity" => classic_liquidity::library(),
        "classic_momentum" => classic_momentum::library(),
        "classic_risk" => classic_risk::library(),
        "classic_value" => classic_value::library(),
        "gtja_alpha191" => gtja_alpha191::library(),
        other => Err(FactorError::UnknownLibrary(other.to_string())),
    }
}

/// Every built-in factor with a one-dimensional plan, as one registry.
///
/// # Errors
///
/// Propagates any library build failure.
pub fn builtin_library_registry() -> FactorResult<FactorRegistry> {
    let mut registry = FactorRegistry::new();
    for name in LIBRARY_NAMES {
        for definition in factor_library(name)?.registry().iter() {
            registry.register(definition.clone())?;
        }
    }
    Ok(registry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_library_names_are_rejected() {
        let error = factor_library("no-such-library").unwrap_err();
        assert_eq!(
            error,
            FactorError::UnknownLibrary("no-such-library".to_string())
        );
    }

    #[test]
    fn every_advertised_library_builds() {
        for name in LIBRARY_NAMES {
            let library = factor_library(name).expect("advertised library builds");
            assert_eq!(library.name(), *name);
            assert!(!library.is_empty(), "{name} is empty");
        }
    }

    #[test]
    fn piotroski_f_score_sums_nine_signals_and_propagates_missing_inputs() {
        let library = factor_library("classic_fundamental").unwrap();
        let timestamps = [20260101, 20260102, 20260103, 20260104];
        let symbols = ["AAA"];
        let fields: Vec<(&str, &[f64])> = vec![
            ("roa", &[0.10, -0.10, 0.03, 0.04]),
            ("prior_roa", &[0.08, 0.02, 0.01, 0.02]),
            ("cfo_to_assets", &[0.12, 0.05, 0.02, 0.03]),
            ("leverage", &[0.30, 0.50, 0.20, 0.20]),
            ("prior_leverage", &[0.40, 0.40, 0.25, 0.30]),
            ("current_ratio", &[1.50, 1.00, 1.10, f64::INFINITY]),
            ("prior_current_ratio", &[1.20, 1.20, 1.00, 0.90]),
            ("shares_outstanding", &[100.0, 110.0, 120.0, 100.0]),
            ("prior_shares_outstanding", &[105.0, 100.0, 115.0, 100.0]),
            ("gross_margin", &[0.40, 0.30, 0.50, 0.50]),
            ("prior_gross_margin", &[0.35, 0.35, 0.45, 0.40]),
            ("asset_turnover", &[0.80, 0.90, f64::NAN, 0.60]),
            ("prior_asset_turnover", &[0.70, 0.80, 0.40, 0.50]),
        ];
        let panel = FactorPanel::new(&timestamps, &symbols, &fields).unwrap();

        let score = library.evaluate_panel("F_SCORE", &panel).unwrap();

        assert_eq!(score.values[0], 9.0);
        assert_eq!(score.values[1], 3.0);
        assert!(score.values[2].is_nan());
        assert!(score.values[3].is_nan());
    }

    #[test]
    fn classic_risk_catalog_uses_market_returns_and_sample_windows() {
        let library = factor_library("classic_risk").unwrap();
        assert_eq!(
            library
                .describe("MARKET_BETA_252D")
                .unwrap()
                .expression
                .as_str(),
            "CORREL(RETURNS, MARKET_RETURNS, 252)*STDDEV_SAMPLE(RETURNS, 252)/STDDEV_SAMPLE(MARKET_RETURNS, 252)"
        );

        let timestamps: Vec<i64> = (0..260).collect();
        let symbols = ["AAA"];
        let market_returns: Vec<f64> = (0..260)
            .map(|index| 0.01 * (index as f64 * 0.13).sin() + 0.003 * (index as f64 * 0.047).cos())
            .collect();
        let returns: Vec<f64> = market_returns
            .iter()
            .map(|market| 0.001 + 1.7 * market)
            .collect();
        let fields: Vec<(&str, &[f64])> =
            vec![("returns", &returns), ("market_returns", &market_returns)];
        let panel = FactorPanel::new(&timestamps, &symbols, &fields).unwrap();

        let beta = library.evaluate_panel("MARKET_BETA_252D", &panel).unwrap();
        assert!(beta.values[..251].iter().all(|value| value.is_nan()));
        assert!((beta.values[251] - 1.7).abs() < 1e-10);
    }

    #[test]
    fn a_factor_exposes_its_expression_and_dependencies() {
        let library = factor_library("alpha158").unwrap();
        let factor = library.get("MA20").expect("MA20 exists");
        // The expression is kept verbatim from the table, so it can be audited
        // against Qlib's `Mean($close, 20)/$close` as a token substitution.
        assert_eq!(factor.expression(), "MA(CLOSE, 20)/CLOSE");
        assert_eq!(factor.dependencies(), ["CLOSE"]);
    }

    #[test]
    fn strict_batch_reports_missing_inputs_and_available_batch_is_explicit() {
        let library = factor_library("alpha158").unwrap();
        let missing = library.missing_series_inputs(&["close"]);

        let kmid_missing = missing.get("KMID").expect("KMID needs open");
        assert_eq!(kmid_missing.len(), 1);
        assert_eq!(kmid_missing[0], "open");
        assert!(missing.get("MA20").is_none());
        let error = library
            .evaluate_all_slices(&[("close", &[10.0, 11.0, 12.0])])
            .unwrap_err()
            .to_string();
        assert!(error.contains("KMID"), "{error}");
        assert!(error.contains("open"), "{error}");

        let available = library
            .evaluate_available_slices(&[("close", &[10.0, 11.0, 12.0])])
            .unwrap();
        assert!(available.contains_key("MA20"));
        assert!(available["STD10"].iter().all(|value| value.is_nan()));
        assert!(!available.contains_key("KMID"));
    }

    #[test]
    fn duplicate_factor_names_are_rejected() {
        let error = FactorLibrary::from_expressions(
            "dupes",
            &[
                ("A", "CLOSE+0", FactorDirection::Neutral),
                ("A", "OPEN+0", FactorDirection::Neutral),
            ],
        )
        .unwrap_err();
        assert_eq!(error, FactorError::DuplicateFactor("A".to_string()));
    }

    #[test]
    fn an_uncompilable_expression_names_the_factor() {
        let error = FactorLibrary::from_expressions(
            "broken",
            &[("A", "CLOSE + ", FactorDirection::Neutral)],
        )
        .unwrap_err();
        let FactorError::Compute(message) = error else {
            panic!("expected a Compute error");
        };
        assert!(message.starts_with("broken/A:"), "message was {message}");
    }
}
