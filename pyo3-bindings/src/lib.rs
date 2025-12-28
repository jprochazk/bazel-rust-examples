use pyo3::prelude::*;

#[pyfunction]
fn evaluate(input: &str) -> PyResult<f64> {
    let expr = parse::parse(input).map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;
    Ok(eval::eval(&expr))
}

#[pymodule]
fn arithmetic(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(evaluate, m)?)?;
    Ok(())
}
