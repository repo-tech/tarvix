//! TARVIX Python Bridge — PyO3 bindings.
//!
//! Connects Python application code to the Rust execution engine. The bridge
//! inspects Python declarations at startup, compiles them into Rust execution
//! metadata, and invokes Python handlers through the GIL only when needed.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use pyo3::prelude::*;
use pyo3::types::PyModule;

/// Initialize the TARVIX Python module.
#[pymodule]
fn tarvix_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<App>()?;
    Ok(())
}

/// The main Tarvix application class exposed to Python.
#[pyclass]
pub struct App {
    title: String,
    version: String,
}

#[pymethods]
impl App {
    #[new]
    pub fn new(title: String, version: String) -> Self {
        Self { title, version }
    }

    pub fn get(&self, path: String) -> PyResult<()> {
        println!("Registering GET {} on app {}", path, self.title);
        Ok(())
    }
}

/// Entry point called from Python to start the server.
#[pyfunction]
fn start_server() -> PyResult<()> {
    println!("Starting TARVIX server...");
    Ok(())
}
