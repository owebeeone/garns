#![allow(dead_code)]
use garns_syntax::*;
mod prototype;
mod resolved_graph;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyModule, PyString};
use std::time::Instant;
pyo3::create_exception!(_garns_native, NativeSyntaxError, PyValueError);
pyo3::create_exception!(_garns_native, NativeLimitError, PyValueError);
use sha2::{Digest, Sha256};

const KEY_NAMES: [&str; 15] = [
    "node",
    "token",
    "text",
    "span",
    "children",
    "start",
    "end",
    "line",
    "column",
    "end_line",
    "end_column",
    "schema",
    "file",
    "source_sha256",
    "root",
];
#[pyclass(module = "_garns_native")]
struct NativeParser {
    engine: Parser,
    keys: Vec<Py<PyString>>,
    symbols: Vec<Py<PyString>>,
    init_ms: f64,
}
impl NativeParser {
    fn span_dict<'py>(&self, py: Python<'py>, span: Option<Span>) -> PyResult<Bound<'py, PyDict>> {
        let zero = Position {
            offset: 0,
            line: 1,
            column: 1,
        };
        let s = span.unwrap_or(Span {
            start: zero,
            end: zero,
        });
        let d = PyDict::new(py);
        for (key, value) in [
            (5, s.start.offset),
            (6, s.end.offset),
            (7, s.start.line),
            (8, s.start.column),
            (9, s.end.line),
            (10, s.end.column),
        ] {
            d.set_item(self.keys[key].bind(py), value)?;
        }
        Ok(d)
    }
    fn value_dict<'py>(&self, py: Python<'py>, value: &Value) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        match value {
            Value::Token(token) => {
                d.set_item(self.keys[1].bind(py), self.symbols[token.kind].bind(py))?;
                d.set_item(self.keys[2].bind(py), token.text.as_str())?;
                d.set_item(self.keys[3].bind(py), self.span_dict(py, Some(token.span))?)?;
            }
            Value::Tree(node) => {
                d.set_item(self.keys[0].bind(py), self.symbols[node.kind].bind(py))?;
                d.set_item(self.keys[3].bind(py), self.span_dict(py, node.span)?)?;
                let children = PyList::empty(py);
                for child in &node.children {
                    children.append(self.value_dict(py, child)?)?;
                }
                d.set_item(self.keys[4].bind(py), children)?;
            }
        }
        Ok(d)
    }
}
fn parse_error(source: &str, failure: Failure) -> PyErr {
    match failure {
        Failure::Internal(message) => PyRuntimeError::new_err(message),
        Failure::Limit => {
            NativeLimitError::new_err(("syntax tree exceeds 128-node depth limit", 0, 1, 1))
        }
        Failure::Syntax { message, byte } => {
            let Some(&position) = Parser::positions(source).get(byte) else {
                return PyRuntimeError::new_err(message);
            };
            NativeSyntaxError::new_err((message, position.offset, position.line, position.column))
        }
    }
}

#[pymethods]
impl NativeParser {
    #[new]
    fn new(py: Python<'_>, expected_sha256: &str) -> PyResult<Self> {
        let tick = Instant::now();
        let engine = Parser::new(expected_sha256).map_err(PyValueError::new_err)?;
        let keys = KEY_NAMES
            .iter()
            .map(|key| PyString::intern(py, key).unbind())
            .collect();
        let symbols = engine
            .table
            .symbols
            .iter()
            .map(|name| PyString::intern(py, name).unbind())
            .collect();
        Ok(Self {
            engine,
            keys,
            symbols,
            init_ms: tick.elapsed().as_secs_f64() * 1000.,
        })
    }
    #[getter]
    fn table_format(&self) -> u32 {
        self.engine.table.format_version
    }
    #[getter]
    fn generator_lark_version(&self) -> &str {
        &self.engine.table.generator_lark_version
    }
    #[getter]
    fn init_ms(&self) -> f64 {
        self.init_ms
    }
    #[getter]
    fn grammar_sha256(&self) -> &str {
        &self.engine.table.grammar_sha256
    }
    fn format_source(
        &self,
        py: Python<'_>,
        source: &str,
    ) -> PyResult<(String, Vec<(usize, usize)>, usize)> {
        let engine = &self.engine;
        let result = py
            .detach(|| engine.format_source(source))
            .map_err(|failure| parse_error(source, failure))?;
        Ok((result.text, result.overflow, result.replacements))
    }

    fn parse_document(
        &self,
        py: Python<'_>,
        source: &str,
        filename: &str,
    ) -> PyResult<(Py<PyDict>, Py<PyDict>)> {
        let tick = Instant::now();
        let engine = &self.engine;
        let (tree, stats) = py
            .detach(|| engine.parse(source))
            .map_err(|failure| parse_error(source, failure))?;
        let parse_ms = tick.elapsed().as_secs_f64() * 1000.;
        let tick = Instant::now();
        let document = PyDict::new(py);
        document.set_item(self.keys[11].bind(py), "garns.cst.v3")?;
        document.set_item(self.keys[12].bind(py), filename)?;
        document.set_item(
            self.keys[13].bind(py),
            format!("{:x}", Sha256::digest(source.as_bytes())),
        )?;
        document.set_item(self.keys[14].bind(py), self.value_dict(py, &tree)?)?;
        let conversion_ms = tick.elapsed().as_secs_f64() * 1000.;
        let tick = Instant::now();
        drop(tree);
        let native_drop_ms = tick.elapsed().as_secs_f64() * 1000.;
        let metrics = PyDict::new(py);
        metrics.set_item("rust_parse_ms", parse_ms)?;
        metrics.set_item("python_conversion_ms", conversion_ms)?;
        metrics.set_item("native_tree_drop_ms", native_drop_ms)?;
        metrics.set_item("tokens", stats.tokens)?;
        metrics.set_item("reductions", stats.reductions)?;
        Ok((document.unbind(), metrics.unbind()))
    }
}
#[pymodule]
fn _garns_native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<NativeParser>()?;
    module.add(
        "NativeSyntaxError",
        module.py().get_type::<NativeSyntaxError>(),
    )?;
    module.add(
        "NativeLimitError",
        module.py().get_type::<NativeLimitError>(),
    )?;
    module.add("MAX_CST_DEPTH", MAX_CST_DEPTH)?;
    // Gate 0 prototype of the Rust resolver (dev-docs/RustResolver-ImplementationPlan-DRAFT.md).
    module.add_class::<prototype::ResolvedPrototype>()?;
    module.add_function(wrap_pyfunction!(prototype::prototype_resolve, module)?)?;
    module.add_function(wrap_pyfunction!(prototype::core_dump, module)?)?;
    resolved_graph::register(module)?;
    module.add("API_VERSION", 2)?;
    Ok(())
}
