//! Python bindings for canonical portfolio factor-return models.

use ::finkit::factor_models::{
    factor_model_spec, factor_model_specs, fit_factor_exposures, fit_factor_model, FactorModelSpec,
    FACTOR_MODEL_NAMES,
};
use ::finkit::latent_factor_models::{fit_apt_pca, fit_ipca, IpcaConfig};
use numpy::{
    PyArray1, PyArray2, PyReadonlyArray1, PyReadonlyArray2, PyReadonlyArray3, PyUntypedArrayMethods,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::collections::BTreeMap;

fn model_error(error: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn matrix_array<'py>(
    py: Python<'py>,
    values: &[f64],
    rows: usize,
    columns: usize,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let nested: Vec<Vec<f64>> = values
        .chunks_exact(columns)
        .take(rows)
        .map(<[f64]>::to_vec)
        .collect();
    PyArray2::from_vec2(py, &nested).map_err(model_error)
}

/// Estimate Connor-Korajczyk style latent factors from a time-by-asset return panel.
///
/// Rows containing a non-finite return are excluded as a whole. Returns a
/// mapping with factor scores, static loadings, asset means, eigenvalues,
/// explained-variance ratios and the number of used dates.
#[pyfunction(name = "fit_apt_pca")]
pub fn fit_apt_pca_py<'py>(
    py: Python<'py>,
    returns: PyReadonlyArray2<'py, f64>,
    n_factors: usize,
) -> PyResult<Bound<'py, PyDict>> {
    let shape = returns.shape();
    let n_periods = shape[0];
    let n_assets = shape[1];
    let data = returns.as_slice().map_err(model_error)?;
    let estimate = fit_apt_pca(data, n_periods, n_assets, n_factors).map_err(model_error)?;

    let output = PyDict::new(py);
    output.set_item(
        "factors",
        matrix_array(
            py,
            &estimate.factors,
            estimate.n_periods,
            estimate.n_factors,
        )?,
    )?;
    output.set_item(
        "loadings",
        matrix_array(
            py,
            &estimate.loadings,
            estimate.n_assets,
            estimate.n_factors,
        )?,
    )?;
    output.set_item("asset_means", PyArray1::from_vec(py, estimate.asset_means))?;
    output.set_item("eigenvalues", PyArray1::from_vec(py, estimate.eigenvalues))?;
    output.set_item(
        "explained_variance_ratio",
        PyArray1::from_vec(py, estimate.explained_variance_ratio),
    )?;
    output.set_item("observations", estimate.observations)?;
    Ok(output)
}

/// Estimate Kelly-Pruitt-Su IPCA from aligned return and characteristic panels.
///
/// Returns factor scores, characteristic loadings, in-sample fitted returns
/// and residuals, plus convergence diagnostics. The factor covariance is
/// normalized to identity. Non-finite return-characteristic pairs are omitted.
#[pyfunction(name = "fit_ipca")]
#[pyo3(signature = (returns, characteristics, n_factors, max_iterations=100, tolerance=1e-7, ridge=0.0))]
pub fn fit_ipca_py<'py>(
    py: Python<'py>,
    returns: PyReadonlyArray2<'py, f64>,
    characteristics: PyReadonlyArray3<'py, f64>,
    n_factors: usize,
    max_iterations: usize,
    tolerance: f64,
    ridge: f64,
) -> PyResult<Bound<'py, PyDict>> {
    let return_shape = returns.shape();
    let characteristic_shape = characteristics.shape();
    if characteristic_shape[0] != return_shape[0] || characteristic_shape[1] != return_shape[1] {
        return Err(PyValueError::new_err(
            "characteristics must match the return panel's time and asset dimensions",
        ));
    }
    let return_data = returns.as_slice().map_err(model_error)?;
    let characteristic_data = characteristics.as_slice().map_err(model_error)?;
    let estimate = fit_ipca(
        return_data,
        characteristic_data,
        return_shape[0],
        return_shape[1],
        characteristic_shape[2],
        IpcaConfig {
            n_factors,
            max_iterations,
            tolerance,
            ridge,
        },
    )
    .map_err(model_error)?;

    let output = PyDict::new(py);
    output.set_item(
        "factors",
        matrix_array(
            py,
            &estimate.factors,
            estimate.n_periods,
            estimate.n_factors,
        )?,
    )?;
    output.set_item(
        "characteristic_loadings",
        matrix_array(
            py,
            &estimate.characteristic_loadings,
            estimate.n_characteristics,
            estimate.n_factors,
        )?,
    )?;
    output.set_item(
        "fitted_returns",
        matrix_array(
            py,
            &estimate.fitted_returns,
            estimate.n_periods,
            estimate.n_assets,
        )?,
    )?;
    output.set_item(
        "residuals",
        matrix_array(
            py,
            &estimate.residuals,
            estimate.n_periods,
            estimate.n_assets,
        )?,
    )?;
    output.set_item("residual_sum_squares", estimate.residual_sum_squares)?;
    output.set_item("observations", estimate.observations)?;
    output.set_item("iterations", estimate.iterations)?;
    output.set_item("converged", estimate.converged)?;
    Ok(output)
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
    m.add_function(wrap_pyfunction!(fit_apt_pca_py, m)?)?;
    m.add_function(wrap_pyfunction!(fit_ipca_py, m)?)?;
    Ok(())
}
