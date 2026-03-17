//! Python extension module entry point.
//!
//! This file wires Rust functions to their Python-callable counterparts using PyO3.
//! All actual logic lives in `core`; this file only handles the FFI boundary and
//! any necessary type conversions.
//!
//! # Exposing a new function to Python
//! 1. Implement the logic in `src/core/`.
//! 2. Add a thin `#[pyfunction]` wrapper here that calls into `core`.
//! 3. Register the wrapper with `m.add_function(...)` inside the module init.
//! 4. Add a typed signature to `python/{{crate_name}}/{{crate_name}}.pyi`.
//! 5. Re-export from `python/{{crate_name}}/__init__.py`.

pub mod cli_meta;
pub mod core;

// Generated code lives in src/generated/. Hand-written code never goes there.
pub mod generated;

#[cfg(feature = "extension-module")]
use pyo3::prelude::*;

/// Returns the GC content of a DNA/RNA sequence as a fraction in `[0.0, 1.0]`.
/// Exposed to Python as `{{crate_name}}.gc_content(sequence)`.
#[cfg(feature = "extension-module")]
#[pyfunction]
fn gc_content(sequence: &str) -> f64 {
    core::gc_content(sequence)
}

/// Python module definition for `{{crate_name}}`.
#[cfg(feature = "extension-module")]
#[pymodule]
fn {{crate_name}}(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(gc_content, m)?)?;
    Ok(())
}
