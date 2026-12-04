//! Python access to the built-in Qlib Alpha158 and Alpha360 feature sets.

use ::finkit::features::{alpha158_features_into, alpha360_into, alpha360_names};
use numpy::{PyArray2, PyArrayMethods, PyReadonlyArray1};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// One built-in feature set, exposed as `finkit.feature_set(name)`.
#[pyclass(name = "FeatureSet", unsendable)]
pub struct PyFeatureSet {
    name: String,
}

#[pymethods]
impl PyFeatureSet {
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        if name.eq_ignore_ascii_case("alpha158") || name.eq_ignore_ascii_case("alpha360") {
            Ok(Self {
                name: name.to_ascii_lowercase(),
            })
        } else {
            Err(PyValueError::new_err(format!(
                "unknown feature set `{name}`; available: {:?}",
                ["alpha158", "alpha360"]
            )))
        }
    }

    /// Feature set name.
    #[getter]
    fn name(&self) -> &str {
        &self.name
    }

    /// Number of feature columns.
    fn __len__(&self) -> usize {
        if self.name == "alpha158" {
            158
        } else {
            360
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "<finkit.FeatureSet {:?} with {} features>",
            self.name,
            self.__len__()
        )
    }

    /// Stable output column names in Qlib order.
    fn names(&self) -> Vec<String> {
        if self.name == "alpha158" {
            ::finkit::factors::builtin::alpha158::EXPRESSIONS
                .iter()
                .map(|(name, _)| (*name).to_string())
                .collect()
        } else {
            alpha360_names()
        }
    }

    /// Evaluate features and return a NumPy matrix with shape `(time, features)`.
    ///
    /// Every input must have the same length. Columns follow the selected
    /// Qlib feature order; warm-up rows use `NaN` where the reference does.
    #[pyo3(signature = (open, high, low, close, vwap, volume))]
    fn evaluate<'py>(
        &self,
        py: Python<'py>,
        open: PyReadonlyArray1<'py, f64>,
        high: PyReadonlyArray1<'py, f64>,
        low: PyReadonlyArray1<'py, f64>,
        close: PyReadonlyArray1<'py, f64>,
        vwap: PyReadonlyArray1<'py, f64>,
        volume: PyReadonlyArray1<'py, f64>,
    ) -> PyResult<Bound<'py, PyArray2<f64>>> {
        let open = open.as_slice()?;
        let high = high.as_slice()?;
        let low = low.as_slice()?;
        let close = close.as_slice()?;
        let vwap = vwap.as_slice()?;
        let volume = volume.as_slice()?;
        let rows = close.len();
        for (name, values) in [
            ("open", open),
            ("high", high),
            ("low", low),
            ("vwap", vwap),
            ("volume", volume),
        ] {
            if values.len() != rows {
                return Err(PyValueError::new_err(format!(
                    "length mismatch for {name}: expected {rows}, got {}",
                    values.len()
                )));
            }
        }

        let columns = self.__len__();
        let output_len = rows.checked_mul(columns).ok_or_else(|| {
            PyValueError::new_err("feature matrix dimensions overflow addressable memory")
        })?;
        let output = unsafe { PyArray2::new(py, [rows, columns], false) };
        let output_ptr = output.data() as usize;
        let library_name = self.name.as_str();
        py.detach(|| -> Result<(), String> {
            let values: &mut [f64] = if output_len == 0 {
                &mut []
            } else {
                unsafe { std::slice::from_raw_parts_mut(output_ptr as *mut f64, output_len) }
            };
            match library_name {
                "alpha360" => alpha360_into(open, high, low, close, vwap, volume, values)
                    .map_err(|error| error.to_string()),
                _ => alpha158_features_into(open, high, low, close, vwap, volume, values)
                    .map_err(|error| error.to_string()),
            }
        })
        .map_err(PyValueError::new_err)?;
        Ok(output)
    }
}

/// Load a built-in feature set by name.
#[pyfunction(name = "feature_set")]
pub fn feature_set_py(name: &str) -> PyResult<PyFeatureSet> {
    PyFeatureSet::new(name)
}

/// Names accepted by `finkit.feature_set`.
#[pyfunction]
pub fn available_feature_sets() -> Vec<&'static str> {
    vec!["alpha158", "alpha360"]
}

/// Register built-in feature set access on the root `finkit` module.
pub fn register_alpha360(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyFeatureSet>()?;
    m.add_function(wrap_pyfunction!(feature_set_py, m)?)?;
    m.add_function(wrap_pyfunction!(available_feature_sets, m)?)?;
    Ok(())
}
