//! Two-axis factor evaluation for aligned `time × symbols` market panels.
//!
//! Time-series operators run independently down each symbol column. Explicit
//! cross-sectional operators (`RANK(x)`, `CS_RANK(x)`, `SCALE(x)`, and
//! `INDNEUTRALIZE(x, group)`) run across each timestamp row. This keeps
//! cross-sectional ranking distinct from the rolling `RANK(x, period)`
//! function used by the single-series formula API.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

use ndarray::Array1;

use crate::data_contract::CrossSectionView;
use crate::factors::{FactorError, FactorResult};
use crate::formula::functions::FormulaFn;
use crate::formula::{
    get_builtin_functions, parse_formula, AstNode, BinaryOperator, FormulaContext, UnaryOperator,
};

static BUILTIN_FUNCTIONS: OnceLock<HashMap<String, FormulaFn>> = OnceLock::new();

/// Aligned named fields for a panel. Each field is row-major with shape
/// `(timestamps.len(), symbols.len())`.
#[derive(Debug, Clone)]
pub struct FactorPanel<'a> {
    timestamps: &'a [i64],
    symbols: &'a [&'a str],
    fields: BTreeMap<String, CrossSectionView<'a>>,
    /// Derived returns and ADV series are shared across a whole panel sweep.
    derived_cache: Arc<Mutex<HashMap<String, Vec<f64>>>>,
}

impl<'a> FactorPanel<'a> {
    /// Construct a panel from named row-major fields.
    pub fn new(
        timestamps: &'a [i64],
        symbols: &'a [&'a str],
        fields: &[(&str, &'a [f64])],
    ) -> FactorResult<Self> {
        if timestamps.is_empty() || symbols.is_empty() {
            return Err(FactorError::InvalidParameter(
                "panel timestamps and symbols must both be non-empty".to_string(),
            ));
        }
        if fields.is_empty() {
            return Err(FactorError::InvalidParameter(
                "panel requires at least one input field".to_string(),
            ));
        }
        let expected = timestamps.len().checked_mul(symbols.len()).ok_or_else(|| {
            FactorError::InvalidParameter("panel dimensions overflow".to_string())
        })?;
        let mut mapped = BTreeMap::new();
        for (index, (name, values)) in fields.iter().enumerate() {
            let key = name.trim().to_ascii_uppercase();
            if key.is_empty() {
                return Err(FactorError::InvalidParameter(
                    "panel field names must not be empty".to_string(),
                ));
            }
            if mapped.contains_key(&key) {
                return Err(FactorError::InvalidParameter(format!(
                    "duplicate panel field: {name}"
                )));
            }
            let view = if index == 0 {
                CrossSectionView::new(timestamps, symbols, values).map_err(|error| {
                    FactorError::InvalidParameter(format!("invalid panel field {name}: {error}"))
                })?
            } else {
                if values.len() != expected {
                    return Err(FactorError::LengthMismatch {
                        name: name.to_string(),
                        expected,
                        actual: values.len(),
                    });
                }
                CrossSectionView {
                    timestamps,
                    symbols,
                    values,
                }
            };
            mapped.insert(key, view);
        }
        Ok(Self {
            timestamps,
            symbols,
            fields: mapped,
            derived_cache: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Ordered timestamps.
    pub fn timestamps(&self) -> &[i64] {
        self.timestamps
    }

    /// Ordered symbol columns.
    pub fn symbols(&self) -> &[&'a str] {
        self.symbols
    }

    /// Field names in deterministic, canonical uppercase order.
    pub fn field_names(&self) -> impl Iterator<Item = &str> {
        self.fields.keys().map(String::as_str)
    }

    /// Evaluate an expression over the panel and return one value per cell.
    pub fn evaluate(&self, expression: &str) -> FactorResult<FactorPanelResult> {
        let ast = parse_formula(expression)
            .map_err(|error| FactorError::Compute(format!("formula parse failed: {error}")))?;
        self.evaluate_ast(&ast)
    }

    /// Evaluate an already-parsed expression. Libraries use this entry point
    /// to amortize parsing across repeated factor evaluations.
    pub(crate) fn evaluate_ast(&self, ast: &AstNode) -> FactorResult<FactorPanelResult> {
        let functions = BUILTIN_FUNCTIONS.get_or_init(get_builtin_functions);
        let values = evaluate_node(ast, self, &functions)?;
        Ok(FactorPanelResult {
            timestamps: self.timestamps.to_vec(),
            symbols: self
                .symbols
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
            values: values.data,
        })
    }
}

/// One computed panel, row-major in `(time, symbols)` order.
#[derive(Debug, Clone, PartialEq)]
pub struct FactorPanelResult {
    /// Timestamp axis.
    pub timestamps: Vec<i64>,
    /// Symbol axis.
    pub symbols: Vec<String>,
    /// Row-major values. Cell `(time, symbol)` is `values[time * symbols.len() + symbol]`.
    pub values: Vec<f64>,
}

impl FactorPanelResult {
    /// Number of timestamp rows.
    pub fn rows(&self) -> usize {
        self.timestamps.len()
    }

    /// Number of symbols.
    pub fn cols(&self) -> usize {
        self.symbols.len()
    }

    /// Read a cell by axis index.
    pub fn get(&self, row: usize, column: usize) -> Option<f64> {
        if row >= self.rows() || column >= self.cols() {
            return None;
        }
        self.values.get(row * self.cols() + column).copied()
    }
}

#[derive(Debug, Clone)]
struct PanelValues {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl PanelValues {
    fn new(rows: usize, cols: usize, data: Vec<f64>) -> FactorResult<Self> {
        let expected = rows.checked_mul(cols).ok_or_else(|| {
            FactorError::InvalidParameter("panel dimensions overflow address space".to_string())
        })?;
        if data.len() != expected {
            return Err(FactorError::LengthMismatch {
                name: "panel result".to_string(),
                expected,
                actual: data.len(),
            });
        }
        Ok(Self { rows, cols, data })
    }

    fn constant(rows: usize, cols: usize, value: f64) -> Self {
        Self {
            rows,
            cols,
            data: vec![value; rows * cols],
        }
    }

    fn column(&self, col: usize) -> Array1<f64> {
        Array1::from_iter((0..self.rows).map(|row| self.data[row * self.cols + col]))
    }

    fn from_columns(rows: usize, cols: usize, columns: Vec<Array1<f64>>) -> FactorResult<Self> {
        let mut data = vec![f64::NAN; rows * cols];
        for (col, values) in columns.into_iter().enumerate() {
            if values.len() != rows {
                return Err(FactorError::LengthMismatch {
                    name: format!("symbol column {col}"),
                    expected: rows,
                    actual: values.len(),
                });
            }
            for (row, value) in values.into_iter().enumerate() {
                data[row * cols + col] = value;
            }
        }
        Self::new(rows, cols, data)
    }
}

fn evaluate_node(
    node: &AstNode,
    panel: &FactorPanel<'_>,
    functions: &HashMap<String, FormulaFn>,
) -> FactorResult<PanelValues> {
    let rows = panel.timestamps.len();
    let cols = panel.symbols.len();
    match node {
        AstNode::Number(value) => Ok(PanelValues::constant(rows, cols, *value)),
        AstNode::Variable(name) => resolve_variable(name, panel),
        AstNode::BinaryOp { op, left, right } => {
            let left = evaluate_node(left, panel, functions)?;
            let right = evaluate_node(right, panel, functions)?;
            let values = left
                .data
                .iter()
                .zip(&right.data)
                .map(|(a, b)| binary_value(op, *a, *b))
                .collect();
            PanelValues::new(rows, cols, values)
        }
        AstNode::UnaryOp { op, expr } => {
            let values = evaluate_node(expr, panel, functions)?;
            let data = values
                .data
                .into_iter()
                .map(|value| match op {
                    UnaryOperator::Neg => -value,
                    UnaryOperator::Not => f64::from(value == 0.0),
                })
                .collect();
            PanelValues::new(rows, cols, data)
        }
        AstNode::FunctionCall { name, args } => {
            let evaluated = args
                .iter()
                .map(|arg| evaluate_node(arg, panel, functions))
                .collect::<FactorResult<Vec<_>>>()?;
            evaluate_call(name, &evaluated, panel, functions)
        }
        AstNode::IfThenElse {
            cond,
            then_branch,
            else_branch,
        } => {
            let cond = evaluate_node(cond, panel, functions)?;
            let then_values = evaluate_node(then_branch, panel, functions)?;
            let else_values = evaluate_node(else_branch, panel, functions)?;
            let data = cond
                .data
                .iter()
                .zip(then_values.data.iter().zip(&else_values.data))
                .map(|(condition, (yes, no))| if *condition != 0.0 { *yes } else { *no })
                .collect();
            PanelValues::new(rows, cols, data)
        }
        AstNode::Assignment { expr, .. }
        | AstNode::Output { expr, .. }
        | AstNode::CompoundAssignment { expr, .. } => evaluate_node(expr, panel, functions),
        AstNode::Statements(statements) => {
            let last = statements.last().ok_or_else(|| {
                FactorError::InvalidParameter(
                    "formula has no value-producing statement".to_string(),
                )
            })?;
            evaluate_node(last, panel, functions)
        }
        _ => Err(FactorError::Compute(
            "panel formulas accept numeric expressions, assignments, and function calls"
                .to_string(),
        )),
    }
}

fn resolve_variable(name: &str, panel: &FactorPanel<'_>) -> FactorResult<PanelValues> {
    let requested = name.to_ascii_uppercase();
    let rows = panel.timestamps.len();
    let cols = panel.symbols.len();
    if let Some(field) = panel.fields.get(&requested) {
        return PanelValues::new(rows, cols, field.values.to_vec());
    }
    let canonical = match requested.as_str() {
        "RET" => "RETURNS",
        "BANCHMARKINDEXCLOSE" | "INDEXCLOSE" => "INDEX_CLOSE",
        "BANCHMARKINDEXOPEN" | "INDEXOPEN" => "INDEX_OPEN",
        "COVIANCE" => "COVARIANCE",
        _ => requested.as_str(),
    };
    if let Some(field) = panel.fields.get(canonical) {
        return PanelValues::new(rows, cols, field.values.to_vec());
    }
    if let Some(level) = canonical.strip_prefix("INDCLASS.") {
        if let Some(field) = panel.fields.get(level) {
            return PanelValues::new(rows, cols, field.values.to_vec());
        }
    }

    if canonical == "RETURNS" {
        if let Some(values) = cached_derived(panel, &canonical) {
            return PanelValues::new(rows, cols, values);
        }
        let close = panel.fields.get("CLOSE").ok_or_else(|| {
            FactorError::MissingInput("close (required to derive returns)".to_string())
        })?;
        let mut output = vec![f64::NAN; rows * cols];
        for row in 1..rows {
            for col in 0..cols {
                let current = close.values[row * cols + col];
                let previous = close.values[(row - 1) * cols + col];
                if current.is_finite() && previous.is_finite() && previous != 0.0 {
                    output[row * cols + col] = current / previous - 1.0;
                }
            }
        }
        cache_derived(panel, canonical.to_string(), &output);
        return PanelValues::new(rows, cols, output);
    }

    if matches!(canonical, "AMOUNT" | "DOLLAR_VOLUME" | "VWAP") {
        if canonical == "AMOUNT" {
            if let Some(field) = panel.fields.get("DOLLAR_VOLUME") {
                return PanelValues::new(rows, cols, field.values.to_vec());
            }
        } else if canonical == "DOLLAR_VOLUME" {
            if let Some(field) = panel.fields.get("AMOUNT") {
                return PanelValues::new(rows, cols, field.values.to_vec());
            }
        }
        let price_or_amount = match canonical {
            "AMOUNT" | "DOLLAR_VOLUME" => panel
                .fields
                .get("VWAP")
                .or_else(|| panel.fields.get("CLOSE")),
            _ => panel
                .fields
                .get("AMOUNT")
                .or_else(|| panel.fields.get("DOLLAR_VOLUME")),
        };
        if let (Some(price), Some(volume)) = (price_or_amount, panel.fields.get("VOLUME")) {
            let output = price
                .values
                .iter()
                .zip(volume.values)
                .map(|(a, b)| {
                    if a.is_finite() && b.is_finite() && *b != 0.0 {
                        if matches!(canonical, "AMOUNT" | "DOLLAR_VOLUME") {
                            a * b
                        } else {
                            a / b
                        }
                    } else {
                        f64::NAN
                    }
                })
                .collect::<Vec<_>>();
            cache_derived(panel, canonical.to_string(), &output);
            return PanelValues::new(rows, cols, output);
        }
    }

    if matches!(canonical, "SEQUENCE" | "HD" | "LD" | "TR" | "DTM" | "DBM") {
        if let Some(values) = cached_derived(panel, canonical) {
            return PanelValues::new(rows, cols, values);
        }
        let close = panel.fields.get("CLOSE");
        let high = panel.fields.get("HIGH");
        let low = panel.fields.get("LOW");
        let open = panel.fields.get("OPEN");
        let mut output = vec![f64::NAN; rows * cols];
        if canonical == "SEQUENCE" {
            for row in 0..rows {
                output[row * cols..(row + 1) * cols].fill((row + 1) as f64);
            }
        } else {
            for row in 0..rows {
                for col in 0..cols {
                    let index = row * cols + col;
                    let previous = if row > 0 { index - cols } else { index };
                    let high_now = high.map(|field| field.values[index]).unwrap_or(f64::NAN);
                    let low_now = low.map(|field| field.values[index]).unwrap_or(f64::NAN);
                    let open_now = open.map(|field| field.values[index]).unwrap_or(f64::NAN);
                    let high_prev = high.map(|field| field.values[previous]).unwrap_or(f64::NAN);
                    let low_prev = low.map(|field| field.values[previous]).unwrap_or(f64::NAN);
                    let close_prev = close
                        .map(|field| field.values[previous])
                        .unwrap_or(f64::NAN);
                    let open_prev = open.map(|field| field.values[previous]).unwrap_or(f64::NAN);
                    output[index] = match canonical {
                        "HD" if row > 0 => high_now - high_prev,
                        "LD" if row > 0 => low_prev - low_now,
                        "TR" if row > 0 => (high_now - low_now)
                            .max((high_now - close_prev).abs())
                            .max((low_now - close_prev).abs()),
                        "DTM" if row > 0 && open_now > open_prev => {
                            (high_now - open_now).max(open_now - open_prev)
                        }
                        "DTM" if row > 0 => 0.0,
                        "DBM" if row > 0 && open_now < open_prev => {
                            (open_now - low_now).max(open_prev - open_now)
                        }
                        "DBM" if row > 0 => 0.0,
                        _ => f64::NAN,
                    };
                }
            }
        }
        cache_derived(panel, canonical.to_string(), &output);
        return PanelValues::new(rows, cols, output);
    }

    if let Some(period) = canonical
        .strip_prefix("ADV")
        .filter(|suffix| !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|suffix| suffix.parse::<usize>().ok())
    {
        if period == 0 {
            return Err(FactorError::InvalidParameter(
                "ADV period must be positive".to_string(),
            ));
        }
        if let Some(values) = cached_derived(panel, &canonical) {
            return PanelValues::new(rows, cols, values);
        }
        let dollar_volume = if let Some(field) = panel
            .fields
            .get("DOLLAR_VOLUME")
            .or_else(|| panel.fields.get("AMOUNT"))
        {
            field.values.to_vec()
        } else {
            let close = panel.fields.get("CLOSE").ok_or_else(|| {
                FactorError::MissingInput(
                    "dollar_volume, or close and volume to derive dollar_volume".to_string(),
                )
            })?;
            let volume = panel.fields.get("VOLUME").ok_or_else(|| {
                FactorError::MissingInput(
                    "dollar_volume, or close and volume to derive dollar_volume".to_string(),
                )
            })?;
            close
                .values
                .iter()
                .zip(volume.values)
                .map(|(price, shares)| {
                    if price.is_finite() && shares.is_finite() {
                        price * shares
                    } else {
                        f64::NAN
                    }
                })
                .collect()
        };
        let mut output = vec![f64::NAN; rows * cols];
        for col in 0..cols {
            let (mut rolling_sum, mut finite_count) = (0.0, 0usize);
            for row in 0..rows {
                let value = dollar_volume[row * cols + col];
                if value.is_finite() {
                    rolling_sum += value;
                    finite_count += 1;
                }
                if row >= period {
                    let expired = dollar_volume[(row - period) * cols + col];
                    if expired.is_finite() {
                        rolling_sum -= expired;
                        finite_count -= 1;
                    }
                }
                if row + 1 >= period && finite_count == period {
                    output[row * cols + col] = rolling_sum / period as f64;
                }
            }
        }
        cache_derived(panel, canonical.to_string(), &output);
        return PanelValues::new(rows, cols, output);
    }

    Err(FactorError::MissingInput(name.to_string()))
}

fn cached_derived(panel: &FactorPanel<'_>, name: &str) -> Option<Vec<f64>> {
    panel.derived_cache.lock().ok()?.get(name).cloned()
}

fn cache_derived(panel: &FactorPanel<'_>, name: String, values: &[f64]) {
    if let Ok(mut cache) = panel.derived_cache.lock() {
        cache.entry(name).or_insert_with(|| values.to_vec());
    }
}

fn amihud_daily_value(daily_return: f64, dollar_volume: f64) -> Option<f64> {
    if !daily_return.is_finite() || !dollar_volume.is_finite() || dollar_volume <= 0.0 {
        return None;
    }
    let value = daily_return.abs() / dollar_volume;
    value.is_finite().then_some(value)
}

fn evaluate_call(
    name: &str,
    args: &[PanelValues],
    panel: &FactorPanel<'_>,
    functions: &HashMap<String, FormulaFn>,
) -> FactorResult<PanelValues> {
    let canonical = name.to_ascii_uppercase();
    let rows = panel.timestamps.len();
    let cols = panel.symbols.len();

    if canonical == "SEQUENCE" && args.len() <= 1 {
        let mut output = vec![f64::NAN; rows * cols];
        for row in 0..rows {
            output[row * cols..(row + 1) * cols].fill((row + 1) as f64);
        }
        return PanelValues::new(rows, cols, output);
    }
    if canonical == "GTJA_ALPHA143" && args.len() == 1 {
        let mut output = vec![f64::NAN; rows * cols];
        for col in 0..cols {
            let mut previous_close = None;
            let mut previous_alpha = 1.0;
            for row in 0..rows {
                let index = row * cols + col;
                let close = args[0].data[index];
                if let Some(previous) = previous_close {
                    if close > previous && previous != 0.0 {
                        previous_alpha *= (close - previous) / previous;
                    }
                }
                output[index] = previous_alpha;
                previous_close = Some(close);
            }
        }
        return PanelValues::new(rows, cols, output);
    }
    if canonical == "FILTER" && args.len() == 2 {
        let values = args[0]
            .data
            .iter()
            .zip(&args[1].data)
            .map(|(value, condition)| {
                if *condition != 0.0 && condition.is_finite() {
                    *value
                } else {
                    f64::NAN
                }
            })
            .collect();
        return PanelValues::new(rows, cols, values);
    }
    if canonical == "SUMIF" && args.len() == 3 {
        let period = positive_period(args[1].data[0], name)?;
        let mut output = vec![f64::NAN; rows * cols];
        for col in 0..cols {
            let mut rolling_sum = 0.0;
            for row in 0..rows {
                let index = row * cols + col;
                if args[2].data[index] != 0.0 && args[2].data[index].is_finite() {
                    rolling_sum += args[0].data[index];
                }
                if row >= period {
                    let expired = (row - period) * cols + col;
                    if args[2].data[expired] != 0.0 && args[2].data[expired].is_finite() {
                        rolling_sum -= args[0].data[expired];
                    }
                }
                if row + 1 >= period {
                    output[index] = rolling_sum;
                }
            }
        }
        return PanelValues::new(rows, cols, output);
    }
    if canonical == "AMIHUD" {
        if args.len() != 3 {
            return Err(FactorError::Compute(
                "AMIHUD requires returns, dollar volume and a rolling period".to_string(),
            ));
        }
        let period = positive_period(args[2].data[0], "AMIHUD")?;
        let mut output = vec![f64::NAN; rows * cols];
        for col in 0..cols {
            let (mut rolling_sum, mut valid_count) = (0.0, 0usize);
            for row in 0..rows {
                let index = row * cols + col;
                if let Some(value) = amihud_daily_value(args[0].data[index], args[1].data[index]) {
                    rolling_sum += value;
                    valid_count += 1;
                }
                if row >= period {
                    let expired = (row - period) * cols + col;
                    if let Some(value) =
                        amihud_daily_value(args[0].data[expired], args[1].data[expired])
                    {
                        rolling_sum -= value;
                        valid_count -= 1;
                    }
                }
                if row + 1 >= period && valid_count > 0 {
                    output[index] = rolling_sum / valid_count as f64;
                }
            }
        }
        return PanelValues::new(rows, cols, output);
    }
    if canonical == "ROLL_SPREAD" {
        if args.len() != 2 {
            return Err(FactorError::Compute(
                "ROLL_SPREAD requires close and a rolling period".to_string(),
            ));
        }
        let period = positive_period(args[1].data[0], "ROLL_SPREAD")?;
        let columns = (0..cols)
            .map(|col| {
                let close = args[0].column(col);
                crate::features::roll_spread(close.as_slice().unwrap_or(&[]), period)
            })
            .collect();
        return PanelValues::from_columns(rows, cols, columns);
    }
    if canonical == "CORWIN_SCHULTZ" {
        if args.len() != 3 {
            return Err(FactorError::Compute(
                "CORWIN_SCHULTZ requires high, low and a rolling period".to_string(),
            ));
        }
        let period = positive_period(args[2].data[0], "CORWIN_SCHULTZ")?;
        let columns = (0..cols)
            .map(|col| {
                let high = args[0].column(col);
                let low = args[1].column(col);
                crate::features::corwin_schultz_spread(
                    high.as_slice().unwrap_or(&[]),
                    low.as_slice().unwrap_or(&[]),
                    period,
                )
            })
            .collect();
        return PanelValues::from_columns(rows, cols, columns);
    }
    if canonical == "COVARIANCE" && args.len() == 3 {
        let period = positive_period(args[2].data[0], name)?;
        let output = (0..cols)
            .map(|col| {
                crate::formula::ops::covariance(
                    args[0].column(col).view(),
                    args[1].column(col).view(),
                    period,
                )
            })
            .collect();
        return PanelValues::from_columns(rows, cols, output);
    }
    if canonical == "REGBETA" && (args.len() == 2 || args.len() == 3) {
        let period = if args.len() == 3 {
            positive_period(args[2].data[0], name)?
        } else {
            return Err(FactorError::Compute(
                "REGBETA requires a response, predictor and rolling period".to_string(),
            ));
        };
        let output = panel_rolling_regression(args, period, false)?;
        return PanelValues::from_columns(rows, cols, output);
    }
    if canonical == "REGRESI" && args.len() >= 3 {
        let period = positive_period(args.last().expect("period argument").data[0], name)?;
        let output = panel_rolling_regression(args, period, true)?;
        return PanelValues::from_columns(rows, cols, output);
    }

    if matches!(canonical.as_str(), "RANK" | "CS_RANK") && args.len() == 1 {
        return cross_sectional_unary(&args[0], |row| crate::formula::ops::percentile_rank(row));
    }
    if matches!(canonical.as_str(), "CS_ZSCORE" | "ZSCORE") && args.len() == 1 {
        return cross_sectional_unary(&args[0], |row| crate::formula::ops::zscore(row));
    }
    if matches!(canonical.as_str(), "SCALE" | "CS_SCALE") && (1..=2).contains(&args.len()) {
        let multiplier = if args.len() == 2 {
            args[1].data[0]
        } else {
            1.0
        };
        return cross_sectional_unary(&args[0], |row| crate::formula::ops::scale(row, multiplier));
    }
    if matches!(canonical.as_str(), "INDNEUTRALIZE" | "CS_INDNEUTRALIZE") && args.len() == 2 {
        let mut output = vec![f64::NAN; rows * cols];
        for row in 0..rows {
            let start = row * cols;
            let values = ndarray::ArrayView1::from(&args[0].data[start..start + cols]);
            let groups = ndarray::ArrayView1::from(&args[1].data[start..start + cols]);
            let neutralized = crate::formula::ops::indneutralize(values, groups);
            output[start..start + cols].copy_from_slice(neutralized.as_slice().unwrap_or(&[]));
        }
        return PanelValues::new(rows, cols, output);
    }
    if matches!(canonical.as_str(), "SIGNEDPOWER" | "SIGNED_POWER") && args.len() == 2 {
        // The exponent can be a time series, so apply it element-wise rather
        // than treating it as a scalar from the first row.
        let mut output_columns = Vec::with_capacity(cols);
        for symbol_index in 0..cols {
            let input = args[0].column(symbol_index);
            let exponent = args[1].column(symbol_index);
            output_columns.push(Array1::from_iter(input.iter().zip(exponent.iter()).map(
                |(&value, &power)| {
                    if value.is_nan() || power.is_nan() {
                        f64::NAN
                    } else {
                        let sign = if value > 0.0 {
                            1.0
                        } else if value < 0.0 {
                            -1.0
                        } else {
                            0.0
                        };
                        sign * value.abs().powf(power)
                    }
                },
            )));
        }
        return PanelValues::from_columns(rows, cols, output_columns);
    }
    if canonical == "DELTA" && args.len() == 2 {
        let period = positive_period(args[1].data[0], "DELTA")?;
        let mut output = Vec::with_capacity(rows * cols);
        for index in 0..rows * cols {
            let row = index / cols;
            output.push(if row < period {
                f64::NAN
            } else {
                args[0].data[index] - args[0].data[index - period * cols]
            });
        }
        return PanelValues::new(rows, cols, output);
    }
    if matches!(canonical.as_str(), "TS_ARGMAX" | "TS_ARGMIN") && args.len() == 2 {
        let period = positive_period(args[1].data[0], name)?;
        let output = (0..cols)
            .map(|col| {
                let input = args[0].column(col);
                if canonical == "TS_ARGMAX" {
                    crate::formula::ops::ts_argmax(input.view(), period)
                } else {
                    crate::formula::ops::ts_argmin(input.view(), period)
                }
            })
            .collect();
        return PanelValues::from_columns(rows, cols, output);
    }
    if matches!(canonical.as_str(), "PRODUCT" | "PROD" | "TS_PRODUCT") && args.len() == 2 {
        let period = positive_period(args[1].data[0], name)?;
        let mut output = vec![f64::NAN; rows * cols];
        for col in 0..cols {
            for row in period.saturating_sub(1)..rows {
                let start = row + 1 - period;
                let window = (start..=row).map(|i| args[0].data[i * cols + col]);
                let mut product = 1.0;
                let mut valid = true;
                for value in window {
                    if !value.is_finite() {
                        valid = false;
                        break;
                    }
                    product *= value;
                }
                if valid {
                    output[row * cols + col] = product;
                }
            }
        }
        return PanelValues::new(rows, cols, output);
    }
    if matches!(
        canonical.as_str(),
        "TS_COVARIANCE" | "COVARIANCE" | "COVIANCE" | "COV"
    ) && args.len() == 3
    {
        let period = positive_period(args[2].data[0], name)?;
        let output = (0..cols)
            .map(|col| {
                crate::formula::ops::covariance(
                    args[0].column(col).view(),
                    args[1].column(col).view(),
                    period,
                )
            })
            .collect();
        return PanelValues::from_columns(rows, cols, output);
    }

    // DECAYLINEAR is the formulaic-alpha weighted decay operator. The regular
    // WMA indicator rejects any non-finite value in the whole input slice,
    // which turns the normal leading warm-up NaNs from nested expressions into
    // an all-NaN result. Evaluate complete rolling windows instead, retaining
    // valid outputs after the warm-up has passed.
    if matches!(canonical.as_str(), "DECAY_LINEAR" | "DECAYLINEAR") && args.len() == 2 {
        let period = positive_period(args[1].data[0], name)?;
        let columns = (0..cols)
            .map(|col| panel_decay_linear(&args[0].column(col), period))
            .collect();
        return PanelValues::from_columns(rows, cols, columns);
    }

    let constant_window = |arg: &PanelValues| {
        let first = *arg.data.first()?;
        (first.is_finite()
            && first >= 1.0
            && first.fract() == 0.0
            && arg.data.iter().all(|value| *value == first))
        .then_some(first)
    };
    let function_name = match canonical.as_str() {
        // The paper defines min(x, d) and max(x, d) as rolling time-series
        // reducers. Keep the general formula engine's element-wise behavior
        // when the second panel argument is data rather than a scalar window.
        "MIN" if args.len() == 2 && constant_window(&args[1]).is_some() => "LLV",
        "MAX" if args.len() == 2 && constant_window(&args[1]).is_some() => "HHV",
        // Match the sample rolling deviation used by the existing formula
        // transcription; the paper leaves the estimator convention unstated.
        "STDDEV" => "STDDEV_SAMPLE",
        "TS_RANK" => "RANK_PCT",
        "TSRANK" => "RANK_PCT",
        "TS_MEAN" => "MA",
        "MEAN" => "MA",
        "TS_MIN" => "LLV",
        "TSMIN" => "LLV",
        "TS_MAX" => "HHV",
        "TSMAX" => "HHV",
        "TS_STDDEV" => "STDDEV_SAMPLE",
        "CORRELATION" | "TS_CORRELATION" | "CORR" => "CORREL",
        "TS_SUM" => "SUM",
        "LOG" => "LN",
        "DELAY" => "REF",
        "DECAY_LINEAR" | "DECAYLINEAR" => "WMA",
        "HIGHDAY" => "HHVBARS",
        "LOWDAY" => "LLVBARS",
        "COVIANCE" | "COV" => "COVARIANCE",
        "PROD" => "PRODUCT",
        other => other,
    };
    let function = functions.get(function_name).ok_or_else(|| {
        FactorError::Compute(format!("unsupported panel formula function: {name}"))
    })?;

    let mut result_columns = Vec::with_capacity(cols);
    for symbol_index in 0..cols {
        let arg_columns: Vec<Array1<f64>> =
            args.iter().map(|arg| arg.column(symbol_index)).collect();
        let context = context_for_symbol(panel, symbol_index);
        let output = function(&context, &arg_columns)
            .map_err(|error| FactorError::Compute(format!("panel function {name}: {error}")))?;
        result_columns.push(output);
    }
    PanelValues::from_columns(rows, cols, result_columns)
}

/// Rolling OLS for GTJA's regression operators. A rolling sufficient-statistics
/// path is used for the one-predictor case; the small multivariate case solves
/// its normal equations over each window.
fn panel_rolling_regression(
    args: &[PanelValues],
    period: usize,
    return_residual: bool,
) -> FactorResult<Vec<Array1<f64>>> {
    let rows = args[0].rows;
    let cols = args[0].cols;
    if args.len() < 3 {
        return Err(FactorError::Compute(
            "rolling regression requires at least one predictor and a period".to_string(),
        ));
    }
    let series_count = args.len() - 1;
    let predictors = series_count - 1;
    if predictors == 1 && !return_residual {
        let mut output_columns = Vec::with_capacity(cols);
        for col in 0..cols {
            let mut output = vec![f64::NAN; rows];
            let (mut sx, mut sy, mut sxx, mut sxy, mut valid) = (0.0, 0.0, 0.0, 0.0, 0usize);
            for row in 0..rows {
                let index = row * cols + col;
                let y = args[0].data[index];
                let x = args[1].data[index];
                if x.is_finite() && y.is_finite() {
                    sx += x;
                    sy += y;
                    sxx += x * x;
                    sxy += x * y;
                    valid += 1;
                }
                if row >= period {
                    let expired = (row - period) * cols + col;
                    let old_y = args[0].data[expired];
                    let old_x = args[1].data[expired];
                    if old_x.is_finite() && old_y.is_finite() {
                        sx -= old_x;
                        sy -= old_y;
                        sxx -= old_x * old_x;
                        sxy -= old_x * old_y;
                        valid -= 1;
                    }
                }
                if row + 1 >= period && valid >= 2 {
                    let n = valid as f64;
                    let centered_xx = sxx - sx * sx / n;
                    let centered_xy = sxy - sx * sy / n;
                    if centered_xx.abs() > crate::utils::NUMERIC_EPSILON {
                        output[row] = centered_xy / centered_xx;
                    }
                }
            }
            output_columns.push(Array1::from_vec(output));
        }
        return Ok(output_columns);
    }
    let mut output_columns = Vec::with_capacity(cols);
    for col in 0..cols {
        let mut output = vec![f64::NAN; rows];
        for row in period.saturating_sub(1)..rows {
            let start = row + 1 - period;
            let mut matrix = vec![vec![0.0; predictors + 2]; predictors + 1];
            let mut observations = 0usize;
            for sample in start..=row {
                let y = args[0].data[sample * cols + col];
                if !y.is_finite() {
                    continue;
                }
                let mut x = Vec::with_capacity(predictors + 1);
                x.push(1.0);
                for predictor in &args[1..series_count] {
                    let value = predictor.data[sample * cols + col];
                    if !value.is_finite() {
                        x.clear();
                        break;
                    }
                    x.push(value);
                }
                if x.len() != predictors + 1 {
                    continue;
                }
                observations += 1;
                for i in 0..=predictors {
                    for j in 0..=predictors {
                        matrix[i][j] += x[i] * x[j];
                    }
                    matrix[i][predictors + 1] += x[i] * y;
                }
            }
            if observations < predictors + 1 {
                continue;
            }
            let Some(coefficients) = solve_normal_equations(matrix, predictors + 1) else {
                continue;
            };
            if return_residual {
                let index = row * cols + col;
                let y = args[0].data[index];
                let mut predicted = coefficients[0];
                let mut valid = y.is_finite();
                for (predictor_index, predictor) in args[1..series_count].iter().enumerate() {
                    let value = predictor.data[index];
                    if !value.is_finite() {
                        valid = false;
                        break;
                    }
                    predicted += coefficients[predictor_index + 1] * value;
                }
                if valid {
                    output[row] = y - predicted;
                }
            } else {
                output[row] = coefficients[1];
            }
        }
        output_columns.push(Array1::from_vec(output));
    }
    Ok(output_columns)
}

fn solve_normal_equations(mut matrix: Vec<Vec<f64>>, size: usize) -> Option<Vec<f64>> {
    for pivot in 0..size {
        let best = (pivot..size).max_by(|left, right| {
            matrix[*left][pivot]
                .abs()
                .total_cmp(&matrix[*right][pivot].abs())
        })?;
        if matrix[best][pivot].abs() <= crate::utils::NUMERIC_EPSILON {
            return None;
        }
        matrix.swap(pivot, best);
        let scale = matrix[pivot][pivot];
        for column in pivot..=size {
            matrix[pivot][column] /= scale;
        }
        for row in 0..size {
            if row == pivot {
                continue;
            }
            let scale = matrix[row][pivot];
            for column in pivot..=size {
                matrix[row][column] -= scale * matrix[pivot][column];
            }
        }
    }
    Some((0..size).map(|row| matrix[row][size]).collect())
}

fn context_for_symbol(panel: &FactorPanel<'_>, symbol: usize) -> FormulaContext {
    let series = |name: &str| -> Array1<f64> {
        panel
            .fields
            .get(name)
            .map(|view| {
                Array1::from_iter(
                    (0..panel.timestamps.len())
                        .map(|row| view.values[row * panel.symbols.len() + symbol]),
                )
            })
            .unwrap_or_else(|| Array1::from_elem(panel.timestamps.len(), f64::NAN))
    };
    let mut context = FormulaContext::new(
        series("OPEN"),
        series("HIGH"),
        series("LOW"),
        series("CLOSE"),
        series("VOLUME"),
        None,
    );
    for (name, view) in &panel.fields {
        let values = Array1::from_iter(
            (0..panel.timestamps.len()).map(|row| view.values[row * panel.symbols.len() + symbol]),
        );
        if name == "AMOUNT" {
            context.amount = Some(values);
        } else if !matches!(name.as_str(), "OPEN" | "HIGH" | "LOW" | "CLOSE" | "VOLUME") {
            context.set_variable(name.clone(), values);
        }
    }
    context
}

fn cross_sectional_unary(
    input: &PanelValues,
    operation: impl Fn(ndarray::ArrayView1<'_, f64>) -> Array1<f64>,
) -> FactorResult<PanelValues> {
    let mut output = Vec::with_capacity(input.rows * input.cols);
    for row in 0..input.rows {
        let start = row * input.cols;
        let result = operation(ndarray::ArrayView1::from(
            &input.data[start..start + input.cols],
        ));
        output.extend(result);
    }
    PanelValues::new(input.rows, input.cols, output)
}

fn positive_period(value: f64, name: &str) -> FactorResult<usize> {
    if !value.is_finite() || value < 1.0 {
        return Err(FactorError::InvalidParameter(format!(
            "{name} period must be a positive integer"
        )));
    }
    Ok(value.floor() as usize)
}

fn panel_decay_linear(input: &Array1<f64>, period: usize) -> Array1<f64> {
    let mut output = Array1::from_elem(input.len(), f64::NAN);
    if period == 0 || input.len() < period {
        return output;
    }

    let mut rolling_sum = 0.0;
    let mut weighted_sum = 0.0;
    let mut invalid_count = 0usize;
    for (index, value) in input.iter().take(period).enumerate() {
        if value.is_finite() {
            rolling_sum += value;
            weighted_sum += (index + 1) as f64 * value;
        } else {
            invalid_count += 1;
        }
    }
    let weight_sum = (period * (period + 1) / 2) as f64;
    if invalid_count == 0 {
        output[period - 1] = weighted_sum / weight_sum;
    }

    for index in period..input.len() {
        let expired = input[index - period];
        let current = input[index];
        let expired_value = if expired.is_finite() { expired } else { 0.0 };
        let current_value = if current.is_finite() { current } else { 0.0 };

        // Existing samples shift one position toward weight 1; the new sample
        // enters at weight `period`.
        weighted_sum += period as f64 * current_value - rolling_sum;
        rolling_sum += current_value - expired_value;
        invalid_count += usize::from(!current.is_finite());
        invalid_count -= usize::from(!expired.is_finite());

        // The O(1) recurrence slowly accumulates roundoff. Formula libraries
        // often feed discrete ranks into this operator, where tiny drift can
        // split mathematically tied outputs and change the next cross-section
        // rank. Recompute one window every `period` updates: this keeps the
        // path O(n) while bounding the drift to a single window span.
        if index % period == 0 {
            rolling_sum = 0.0;
            weighted_sum = 0.0;
            invalid_count = 0;
            let start = index + 1 - period;
            for (window_index, value) in input.iter().skip(start).take(period).enumerate() {
                if value.is_finite() {
                    rolling_sum += value;
                    weighted_sum += (window_index + 1) as f64 * value;
                } else {
                    invalid_count += 1;
                }
            }
        }

        if invalid_count == 0 {
            output[index] = weighted_sum / weight_sum;
        }
    }
    output
}

fn binary_value(op: &BinaryOperator, left: f64, right: f64) -> f64 {
    match op {
        BinaryOperator::Add => left + right,
        BinaryOperator::Sub => left - right,
        BinaryOperator::Mul => left * right,
        BinaryOperator::Div => left / right,
        BinaryOperator::Mod => left % right,
        BinaryOperator::Pow => left.powf(right),
        BinaryOperator::Gt => f64::from(left > right),
        BinaryOperator::Lt => f64::from(left < right),
        BinaryOperator::Gte => f64::from(left >= right),
        BinaryOperator::Lte => f64::from(left <= right),
        BinaryOperator::Eq => f64::from(left == right),
        BinaryOperator::Neq => f64::from(left != right),
        BinaryOperator::And => f64::from(left != 0.0 && right != 0.0),
        BinaryOperator::Or => f64::from(left != 0.0 || right != 0.0),
        BinaryOperator::Xor => f64::from((left != 0.0) ^ (right != 0.0)),
        BinaryOperator::StringConcat => f64::NAN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel<'a>(
        timestamps: &'a [i64],
        symbols: &'a [&'a str],
        fields: &[(&str, &'a [f64])],
    ) -> FactorPanel<'a> {
        FactorPanel::new(timestamps, symbols, fields).unwrap()
    }

    #[test]
    fn rolling_operators_run_down_symbol_columns_and_rank_runs_across_rows() {
        let dates = [1, 2, 3];
        let symbols = ["A", "B"];
        let close = [1.0, 10.0, 2.0, 20.0, 3.0, 30.0];
        let data = panel(&dates, &symbols, &[("close", &close)]);

        let delayed = data.evaluate("REF(CLOSE, 1)").unwrap();
        assert!(delayed.get(0, 0).unwrap().is_nan());
        assert_eq!(delayed.get(1, 0), Some(1.0));
        assert_eq!(delayed.get(1, 1), Some(10.0));

        let ranked = data.evaluate("RANK(CLOSE)").unwrap();
        assert_eq!(ranked.get(0, 0), Some(0.0));
        assert_eq!(ranked.get(0, 1), Some(1.0));
        assert_eq!(ranked.get(2, 1), Some(1.0));
    }

    #[test]
    fn cross_sectional_rank_averages_ties_and_skips_nan_per_timestamp() {
        let dates = [1, 2];
        let symbols = ["A", "B", "C", "D"];
        let close = [10.0, 10.0, 30.0, f64::NAN, 7.0, 9.0, 11.0, 13.0];
        let data = panel(&dates, &symbols, &[("close", &close)]);

        let ranked = data.evaluate("RANK(CLOSE)").unwrap();
        assert_eq!(ranked.get(0, 0), Some(0.25));
        assert_eq!(ranked.get(0, 1), Some(0.25));
        assert_eq!(ranked.get(0, 2), Some(1.0));
        assert!(ranked.get(0, 3).unwrap().is_nan());
        assert_eq!(ranked.get(1, 0), Some(0.0));
        assert_eq!(ranked.get(1, 1), Some(1.0 / 3.0));
        assert_eq!(ranked.get(1, 2), Some(2.0 / 3.0));
        assert_eq!(ranked.get(1, 3), Some(1.0));
    }

    #[test]
    fn decay_linear_uses_the_full_triangular_weight_sum_and_recovers_after_warmup() {
        let dates = [1, 2, 3, 4, 5];
        let symbols = ["A"];
        let close = [f64::NAN, 1.0, 2.0, 3.0, 4.0];
        let data = panel(&dates, &symbols, &[("close", &close)]);

        let result = data.evaluate("DECAYLINEAR(CLOSE, 3)").unwrap();

        assert!(result.get(0, 0).unwrap().is_nan());
        assert!(result.get(1, 0).unwrap().is_nan());
        assert_eq!(result.get(3, 0), Some(14.0 / 6.0));
        assert_eq!(result.get(4, 0), Some(20.0 / 6.0));
    }

    #[test]
    fn panel_correlation_does_not_turn_a_long_constant_rank_window_into_a_signal() {
        let timestamps: Vec<i64> = (0..520).map(i64::from).collect();
        let symbols = ["A"];
        let mut left: Vec<f64> = (0..356)
            .map(|index| 0.5 + (index as f64 * 0.17).sin() * 0.4)
            .collect();
        left.extend(std::iter::repeat_n(0.0, timestamps.len() - left.len()));
        let right: Vec<f64> = (0..timestamps.len())
            .map(|index| {
                if index < 60 {
                    f64::NAN
                } else {
                    (index as f64 * 0.11).cos()
                }
            })
            .collect();
        let fields = [("X", left.as_slice()), ("Y", right.as_slice())];
        let data = FactorPanel::new(&timestamps, &symbols, &fields).unwrap();

        let correlation = data.evaluate("CORR(X, Y, 4)").unwrap();

        assert!(correlation.get(359, 0).unwrap().is_nan());
        assert!(correlation.get(360, 0).unwrap().is_nan());
    }

    #[test]
    fn time_series_rank_uses_trailing_window_and_averages_ties() {
        let dates = [1, 2, 3, 4, 5];
        let symbols = ["A"];
        let close = [1.0, 1.0, 3.0, 2.0, 2.0];
        let data = panel(&dates, &symbols, &[("close", &close)]);

        let ranked = data.evaluate("TSRANK(CLOSE, 3)").unwrap();
        assert!(ranked.get(0, 0).unwrap().is_nan());
        assert!(ranked.get(1, 0).unwrap().is_nan());
        assert_eq!(ranked.get(2, 0), Some(1.0));
        assert_eq!(ranked.get(3, 0), Some(2.0 / 3.0));
        assert_eq!(ranked.get(4, 0), Some(0.5));
    }

    #[test]
    fn indneutralize_demeans_per_date_and_preserves_missing_groups() {
        let dates = [1, 2];
        let symbols = ["A", "B", "C", "D"];
        let close = [10.0, 14.0, 21.0, 25.0, 3.0, 6.0, 9.0, 12.0];
        let group = [1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 2.0, f64::NAN];
        let data = panel(&dates, &symbols, &[("close", &close), ("group", &group)]);

        let neutralized = data.evaluate("INDNEUTRALIZE(CLOSE, GROUP)").unwrap();
        assert_eq!(neutralized.get(0, 0), Some(-2.0));
        assert_eq!(neutralized.get(0, 1), Some(2.0));
        assert_eq!(neutralized.get(0, 2), Some(-2.0));
        assert_eq!(neutralized.get(0, 3), Some(2.0));
        assert_eq!(neutralized.get(1, 0), Some(-1.5));
        assert_eq!(neutralized.get(1, 1), Some(1.5));
        assert_eq!(neutralized.get(1, 2), Some(0.0));
        assert!(neutralized.get(1, 3).unwrap().is_nan());
    }

    #[test]
    fn nested_cross_section_and_time_series_calls_compose_in_one_expression() {
        let dates = [1, 2, 3];
        let symbols = ["A", "B", "C"];
        let close = [1., 10., 100., 2., 20., 200., 3., 30., 300.];
        let data = panel(&dates, &symbols, &[("close", &close)]);
        let result = data.evaluate("MA(CS_RANK(CLOSE), 2)").unwrap();
        assert!(result.get(0, 0).unwrap().is_nan());
        assert!(result.get(2, 0).unwrap().abs() < 1e-12);
        assert!((result.get(2, 2).unwrap() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn amihud_rolling_mean_uses_absolute_return_and_skips_invalid_dollar_volume() {
        let dates = [1, 2, 3, 4];
        let symbols = ["A"];
        let returns = [f64::NAN, 0.1, -0.1, 0.2];
        let dollar_volume = [100.0, 100.0, 0.0, 200.0];
        let data = panel(
            &dates,
            &symbols,
            &[("returns", &returns), ("dollar_volume", &dollar_volume)],
        );

        let result = data.evaluate("AMIHUD(RETURNS, DOLLAR_VOLUME, 2)").unwrap();

        assert!(result.get(0, 0).unwrap().is_nan());
        assert!((result.get(1, 0).unwrap() - 0.001).abs() < 1e-12);
        assert!((result.get(2, 0).unwrap() - 0.001).abs() < 1e-12);
        assert!((result.get(3, 0).unwrap() - 0.001).abs() < 1e-12);
    }

    #[test]
    fn amihud_derives_dollar_volume_from_close_and_share_volume() {
        let dates = [1, 2, 3];
        let symbols = ["A"];
        let close = [100.0, 110.0, 99.0];
        let volume = [10.0, 10.0, 10.0];
        let data = panel(&dates, &symbols, &[("close", &close), ("volume", &volume)]);

        let result = data.evaluate("AMIHUD(RETURNS, DOLLAR_VOLUME, 2)").unwrap();

        assert!(result.get(0, 0).unwrap().is_nan());
        assert!((result.get(1, 0).unwrap() - (0.1 / 1_100.0)).abs() < 1e-12);
        let expected = ((0.1 / 1_100.0) + (0.1 / 990.0)) / 2.0;
        assert!((result.get(2, 0).unwrap() - expected).abs() < 1e-12);
    }

    #[test]
    fn group_neutralization_uses_each_date_and_group_independently() {
        let dates = [1, 2];
        let symbols = ["A", "B", "C", "D"];
        let close = [10., 20., 30., 40., 20., 30., 40., 50.];
        let sector = [1., 1., 2., 2., 1., 1., 2., 2.];
        let data = panel(&dates, &symbols, &[("close", &close), ("sector", &sector)]);
        let result = data.evaluate("INDNEUTRALIZE(CLOSE, SECTOR)").unwrap();
        assert_eq!(result.get(0, 0), Some(-5.0));
        assert_eq!(result.get(0, 1), Some(5.0));
        assert_eq!(result.get(0, 2), Some(-5.0));
        assert_eq!(result.get(1, 0), Some(-5.0));
        assert_eq!(result.get(1, 3), Some(5.0));
    }

    #[test]
    fn common_market_variables_are_derived_with_per_symbol_history() {
        let dates = [1, 2, 3];
        let symbols = ["A", "B"];
        let close = [2., 10., 4., 10., 6., 10.];
        let volume = [100., 1., 100., 1., 100., 1.];
        let data = panel(&dates, &symbols, &[("close", &close), ("volume", &volume)]);

        let adv = data.evaluate("ADV2").unwrap();
        assert!(adv.get(0, 0).unwrap().is_nan());
        assert_eq!(adv.get(1, 0), Some(300.0));
        assert_eq!(adv.get(2, 0), Some(500.0));

        let returns = data.evaluate("RETURNS").unwrap();
        assert!(returns.get(0, 0).unwrap().is_nan());
        assert_eq!(returns.get(1, 0), Some(1.0));
        assert_eq!(returns.get(2, 0), Some(0.5));
    }

    #[test]
    fn built_in_library_factors_are_evaluable_over_panel_axes() {
        let dates = [1, 2, 3];
        let symbols = ["A", "B"];
        let open = [10., 20., 11., 21., 12., 22.];
        let high = [11., 21., 12., 22., 13., 23.];
        let low = [9., 19., 10., 20., 11., 21.];
        let close = [10.5, 20.5, 11.5, 21.5, 12.5, 22.5];
        let volume = [100., 200., 110., 210., 120., 220.];
        let data = panel(
            &dates,
            &symbols,
            &[
                ("open", &open),
                ("high", &high),
                ("low", &low),
                ("close", &close),
                ("volume", &volume),
            ],
        );
        let library = crate::factors::builtin::factor_library("gtja_alpha191").unwrap();
        let result = library.evaluate_panel("Alpha1", &data).unwrap();
        assert_eq!(result.rows(), 3);
        assert_eq!(result.cols(), 2);
        assert!(result.get(0, 0).unwrap().is_nan());
    }

    #[test]
    fn panel_rejects_misaligned_field_sizes_and_duplicate_fields() {
        let dates = [1, 2];
        let symbols = ["A", "B"];
        assert!(FactorPanel::new(&dates, &symbols, &[("close", &[1.0])]).is_err());
        let values = [1.0; 4];
        assert!(
            FactorPanel::new(&dates, &symbols, &[("close", &values), ("CLOSE", &values)]).is_err()
        );
    }
}
