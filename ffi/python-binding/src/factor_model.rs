//! Python bindings for canonical portfolio factor-return models.

use ::finkit::factor_models::{
    factor_model_spec, factor_model_specs, fit_factor_exposures, fit_factor_model, FactorModelSpec,
    FACTOR_MODEL_NAMES,
};
use numpy::{PyArray1, PyReadonlyArray1};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::collections::BTreeMap;

fn model_error(error: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn resolved_spec(name: &str) -> PyResult<&'static FactorModelSpec> {
    factor_model_spec(name).map_err(model_error)
}

/// A canonical portfolio factor-return model specification.
#[pyclass(name = "FactorModel", frozen)]
pub struct PyFactorModel {
    id: &'static str,
}

#[pymethods]
impl PyFactorModel {
    #[getter]
    fn name(&self) -> &'static str {
        self.id
    }

    #[getter]
    fn required_factors(&self) -> PyResult<Vec<&'static str>> {
        Ok(resolved_spec(self.id)?.factors.to_vec())
    }

    /// Model metadata including factor order, excess-return contract and source.
    fn describe<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let spec = resolved_spec(self.id)?;
        let output = PyDict::new(py);
        output.set_item("id", spec.id)?;
        output.set_item("name", spec.name)?;
        output.set_item("factors", spec.factors)?;
        output.set_item(
            "dependent_returns_are_excess",
            spec.dependent_returns_are_excess,
        )?;
        output.set_item("source", spec.source)?;
        Ok(output)
    }

    /// Fit exposures from aligned asset excess returns and factor return columns.
    ///
    /// The returned mapping contains `alpha`, `exposures`, `r_squared`,
    /// `residuals`, and `observations`. Rows with non-finite values are omitted
    /// by OLS and have NaN residuals at their original positions.
    fn fit<'py>(
        &self,
        py: Python<'py>,
        asset_excess_returns: PyReadonlyArray1<'py, f64>,
        factor_returns: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let asset_returns = asset_excess_returns.as_slice().map_err(model_error)?;
        let mut names = Vec::with_capacity(factor_returns.len());
        let mut arrays = Vec::with_capacity(factor_returns.len());
        for (key, value) in factor_returns.iter() {
            let name = key
                .extract::<String>()
                .map_err(|_| PyValueError::new_err("factor return column names must be strings"))?;
            let array = value.extract::<PyReadonlyArray1<'py, f64>>().map_err(|_| {
                PyValueError::new_err(format!(
                    "factor return `{name}` must be a one-dimensional float64 NumPy array"
                ))
            })?;
            array.as_slice().map_err(|error| {
                PyValueError::new_err(format!(
                    "factor return `{name}` must be C-contiguous: {error}"
                ))
            })?;
            names.push(name);
            arrays.push(array);
        }
        let mut borrowed = BTreeMap::new();
        for (name, array) in names.into_iter().zip(&arrays) {
            borrowed.insert(
                name,
                array.as_slice().map_err(|error| {
                    PyValueError::new_err(format!("could not borrow factor return array: {error}"))
                })?,
            );
        }
        let fit = fit_factor_model(self.id, asset_returns, &borrowed).map_err(model_error)?;

        let output = PyDict::new(py);
        let exposures = PyDict::new(py);
        for (name, value) in fit.exposures {
            exposures.set_item(name, value)?;
        }
        output.set_item("model", fit.model)?;
        output.set_item("alpha", fit.intercept)?;
        output.set_item("exposures", exposures)?;
        output.set_item("r_squared", fit.r_squared)?;
        output.set_item("residuals", PyArray1::from_vec(py, fit.residuals))?;
        output.set_item("observations", fit.observations)?;
        Ok(output)
    }
}

/// Return a model object by canonical name or supported short alias.
#[pyfunction(name = "factor_model")]
pub fn factor_model_py(name: &str) -> PyResult<PyFactorModel> {
    let spec = resolved_spec(name)?;
    Ok(PyFactorModel { id: spec.id })
}

/// List the canonical portfolio factor-return models.
#[pyfunction]
pub fn available_factor_models() -> Vec<&'static str> {
    FACTOR_MODEL_NAMES.to_vec()
}

/// Return metadata for every canonical model.
#[pyfunction]
pub fn factor_model_catalog<'py>(py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
    factor_model_specs()
        .iter()
        .map(|spec| {
            let output = PyDict::new(py);
            output.set_item("id", spec.id)?;
            output.set_item("name", spec.name)?;
            output.set_item("factors", spec.factors)?;
            output.set_item(
                "dependent_returns_are_excess",
                spec.dependent_returns_are_excess,
            )?;
            output.set_item("source", spec.source)?;
            Ok(output)
        })
        .collect()
}

/// Fit a caller-defined factor set (including user-licensed risk-model factors).
#[pyfunction(name = "fit_factor_exposures")]
pub fn fit_factor_exposures_py<'py>(
    py: Python<'py>,
    asset_excess_returns: PyReadonlyArray1<'py, f64>,
    factor_returns: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyDict>> {
    let asset_returns = asset_excess_returns.as_slice().map_err(model_error)?;
    let mut names = Vec::with_capacity(factor_returns.len());
    let mut arrays = Vec::with_capacity(factor_returns.len());
    for (key, value) in factor_returns.iter() {
        let name = key
            .extract::<String>()
            .map_err(|_| PyValueError::new_err("factor return column names must be strings"))?;
        let array = value.extract::<PyReadonlyArray1<'py, f64>>().map_err(|_| {
            PyValueError::new_err(format!(
                "factor return `{name}` must be a one-dimensional float64 NumPy array"
            ))
        })?;
        array.as_slice().map_err(|error| {
            PyValueError::new_err(format!(
                "factor return `{name}` must be C-contiguous: {error}"
            ))
        })?;
        names.push(name);
        arrays.push(array);
    }
    let mut borrowed = BTreeMap::new();
    for (name, array) in names.into_iter().zip(&arrays) {
        borrowed.insert(
            name,
            array.as_slice().map_err(|error| {
                PyValueError::new_err(format!("could not borrow factor return array: {error}"))
            })?,
        );
    }
    let fit = fit_factor_exposures(asset_returns, &borrowed).map_err(model_error)?;

    let output = PyDict::new(py);
    let exposures = PyDict::new(py);
    for (name, value) in fit.exposures {
        exposures.set_item(name, value)?;
    }
    output.set_item("model", "custom")?;
    output.set_item("alpha", fit.intercept)?;
    output.set_item("exposures", exposures)?;
    output.set_item("r_squared", fit.r_squared)?;
    output.set_item("residuals", PyArray1::from_vec(py, fit.residuals))?;
    output.set_item("observations", fit.observations)?;
    Ok(output)
}

/// Register the model API on the native Python module.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyFactorModel>()?;
    m.add_function(wrap_pyfunction!(factor_model_py, m)?)?;
    m.add_function(wrap_pyfunction!(available_factor_models, m)?)?;
    m.add_function(wrap_pyfunction!(factor_model_catalog, m)?)?;
    m.add_function(wrap_pyfunction!(fit_factor_exposures_py, m)?)?;
    Ok(())
}
