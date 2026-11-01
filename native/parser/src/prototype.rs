//! Gate 0 prototype bindings: resolve with the GIL released, then hand the result to
//! Python either by copying it into Python objects or through a lazy handle.
//!
//! Resolution, including rendering the creations, runs on the sized resolution thread;
//! the summary only reads the rendered strings. Every prototype entry point runs under
//! `stack::guard`, so a panic on Python's thread raises `RuntimeError` with an
//! `E_INTERNAL` message, as one on the resolution thread does, never PyO3's
//! `PanicException`. Bad input raises `ValueError`.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use garns_resolver::prototype::{resolve, Outcome, Term};
use garns_resolver::stack;
use garns_syntax::Parser;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};

fn parser() -> PyResult<&'static Parser> {
    static PARSER: OnceLock<Result<Parser, String>> = OnceLock::new();
    PARSER
        .get_or_init(Parser::embedded)
        .as_ref()
        .map_err(|e| PyValueError::new_err(e.clone()))
}

/// A resolver error as a Python exception: an `E_INTERNAL` error (a panic, an internal
/// parser failure, or a resolution thread that cannot start) raises `RuntimeError`, an
/// `Exception` the validator reports as `E_INTERNAL`; anything else is bad input and
/// raises `ValueError`.
fn resolver_error(message: String) -> PyErr {
    if message.starts_with("E_INTERNAL") {
        PyRuntimeError::new_err(message)
    } else {
        PyValueError::new_err(message)
    }
}

/// Run a prototype entry point under `stack::guard`: a panic raises
/// `RuntimeError("E_INTERNAL: <payload>")`.
fn guarded<T>(entry: impl FnOnce() -> PyResult<T>) -> PyResult<T> {
    stack::guard(entry).unwrap_or_else(|message| Err(PyRuntimeError::new_err(message)))
}

fn term_tuple<'py>(py: Python<'py>, term: &Term) -> PyResult<Bound<'py, PyTuple>> {
    let (kind, value): (&str, i128) = match *term {
        Term::Builtin(name) => ("builtin", i128::from(name)),
        Term::Int(value) => ("int", value),
        Term::Family(family) => ("family", i128::from(family)),
        Term::Instance(instance) => ("instance", i128::from(instance)),
        Term::Pack(pack) => ("pack", i128::from(pack)),
    };
    (kind, value).into_pyobject(py)
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}

/// Diagnostics, creations, counters and timings. The creations were rendered on the
/// resolution thread; only their strings are read here.
fn summary<'py>(py: Python<'py>, outcome: &Outcome, max_depth: usize) -> PyResult<Bound<'py, PyDict>> {
    let result = PyDict::new(py);
    let diagnostics = PyList::empty(py);
    for d in &outcome.diagnostics {
        diagnostics.append((d.code, d.message.as_str(), d.line, d.column))?;
    }
    result.set_item("diagnostics", diagnostics)?;
    let creations = PyList::empty(py);
    for c in &outcome.creations {
        creations.append((c.name.as_str(), c.rendered.as_str()))?;
    }
    result.set_item("creations", creations)?;
    let counters = PyDict::new(py);
    let c = &outcome.counters;
    for (key, value) in [
        ("lookups", c.lookups), ("pattern_comparisons", c.pattern_comparisons),
        ("pack_comparisons", c.pack_comparisons), ("terms", c.terms), ("instances", c.instances),
        ("selections", c.selections), ("member_resolutions", c.member_resolutions),
    ] {
        counters.set_item(key, value)?;
    }
    result.set_item("counters", counters)?;
    result.set_item("deepest", outcome.deepest)?;
    result.set_item("stack_bytes", outcome.stack_bytes)?;
    result.set_item("stack_reservation", stack::reservation(max_depth))?;
    let timings = &outcome.timings;
    result.set_item("parse_ms", milliseconds(timings.parse))?;
    result.set_item("resolve_ms", milliseconds(timings.resolution))?;
    result.set_item("render_ms", milliseconds(timings.rendering))?;
    result.set_item("thread_start_ms", milliseconds(timings.thread_start))?;
    result.set_item("join_ms", milliseconds(timings.join))?;
    result.set_item("release_ms", milliseconds(timings.release))?;
    Ok(result)
}

/// Copy every instance, term and pack array into Python objects.
fn copy<'py>(py: Python<'py>, result: &Bound<'py, PyDict>, outcome: &Outcome) -> PyResult<()> {
    let instances = PyList::empty(py);
    for (family, arguments) in &outcome.instances {
        instances.append((outcome.names[*family as usize].as_str(), arguments.clone()))?;
    }
    result.set_item("instances", instances)?;
    let terms = PyList::empty(py);
    for term in &outcome.terms {
        terms.append(term_tuple(py, term)?)?;
    }
    result.set_item("terms", terms)?;
    result.set_item("pack_layouts", outcome.pack_layouts.clone())?;
    result.set_item("pack_arrays", outcome.pack_arrays.clone())?;
    Ok(())
}

/// The resolved prototype, held in Rust; Python reads it lazily.
#[pyclass(module = "_garns_native", frozen)]
pub struct ResolvedPrototype {
    outcome: Outcome,
}

#[pymethods]
impl ResolvedPrototype {
    fn instance_count(&self) -> PyResult<usize> {
        guarded(|| Ok(self.outcome.instances.len()))
    }
    /// (family name, argument term IDs) of one instance.
    fn instance(&self, index: usize) -> PyResult<(String, Vec<u32>)> {
        guarded(|| {
            let (family, arguments) =
                self.outcome.instances.get(index).ok_or_else(|| PyValueError::new_err("no such instance"))?;
            Ok((self.outcome.names[*family as usize].clone(), arguments.clone()))
        })
    }
    fn term<'py>(&self, py: Python<'py>, index: usize) -> PyResult<Bound<'py, PyTuple>> {
        guarded(|| term_tuple(py, self.outcome.terms.get(index).ok_or_else(|| PyValueError::new_err("no such term"))?))
    }
    /// (array, start, end) of a pack: the shared storage, never a copy.
    fn pack_layout(&self, pack: usize) -> PyResult<(u32, u32, u32)> {
        guarded(|| self.outcome.pack_layouts.get(pack).copied().ok_or_else(|| PyValueError::new_err("no such pack")))
    }
    fn pack_array(&self, array: usize) -> PyResult<Vec<u32>> {
        guarded(|| self.outcome.pack_arrays.get(array).cloned().ok_or_else(|| PyValueError::new_err("no such array")))
    }
}

/// Resolve `source` with the GIL released. `mode`: "summary", "copy" (every instance,
/// term and pack array as Python objects) or "handle" (a lazy `ResolvedPrototype`).
///
/// Timings in the result, in milliseconds: `parse_ms` and `resolve_ms` (with its parts
/// `thread_start_ms` and `join_ms`) from `prototype::resolve`, `release_ms` for releasing
/// the syntax tree, `summary_ms` for building the summary, and `build_ms` for building
/// the copy or the handle (and releasing the Rust result where it is no longer needed).
#[pyfunction]
#[pyo3(signature = (source, max_depth=65_536, mode="summary"))]
pub fn prototype_resolve<'py>(py: Python<'py>, source: &str, max_depth: usize, mode: &str) -> PyResult<Bound<'py, PyAny>> {
    guarded(|| {
        if !matches!(mode, "summary" | "copy" | "handle") {
            return Err(PyValueError::new_err(format!("unknown mode {mode}")));
        }
        let parser = parser()?;
        let outcome = py.detach(|| resolve(parser, source, max_depth)).map_err(resolver_error)?;
        let tick = Instant::now();
        let result = summary(py, &outcome, max_depth)?;
        let summary_ms = milliseconds(tick.elapsed());
        let tick = Instant::now();
        match mode {
            "copy" => {
                copy(py, &result, &outcome)?;
                drop(outcome);
            }
            "handle" => {
                result.set_item("handle", Py::new(py, ResolvedPrototype { outcome })?)?;
            }
            _ => {
                drop(outcome);
            }
        }
        let build_ms = milliseconds(tick.elapsed());
        result.set_item("summary_ms", summary_ms)?;
        result.set_item("build_ms", build_ms)?;
        Ok(result.into_any())
    })
}

/// Phase 2 parity: parse, collect and link `files_json` (a JSON list of
/// `{"path", "source"}` with resolved paths) and return the canonical core dump as JSON.
#[pyfunction]
pub fn core_dump(py: Python<'_>, files_json: &str) -> PyResult<String> {
    #[derive(serde::Deserialize)]
    struct File {
        path: String,
        source: String,
    }
    let parser = parser()?;
    let files: Vec<File> = serde_json::from_str(files_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let files: Vec<(String, String)> = files.into_iter().map(|f| (f.path, f.source)).collect();
    let dump = py
        .detach(|| garns_resolver::declarations::core_dump(parser, &files))
        .map_err(PyValueError::new_err)?;
    Ok(dump.to_string())
}
