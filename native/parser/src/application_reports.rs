//! Report bindings consume a loaded CST snapshot, not a second filesystem read.
//! The shared parser table supplies symbol IDs; this conversion does not parse
//! source, resolve names, or fall back to Python semantic evaluation.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use garns_resolver::{application_report, stack};
use garns_syntax::{MAX_CST_DEPTH, Node, Parser, Position, Span, Token, Value};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyInt, PyList, PyModule};

fn invalid(message: &str) -> PyErr {
    PyValueError::new_err(format!("E_CST_FORMAT: {message}"))
}

fn parser() -> PyResult<&'static Parser> {
    static PARSER: OnceLock<Result<Parser, String>> = OnceLock::new();
    PARSER
        .get_or_init(Parser::embedded)
        .as_ref()
        .map_err(|message| PyRuntimeError::new_err(message.clone()))
}

fn required<'py>(value: &Bound<'py, PyDict>, key: &str) -> PyResult<Bound<'py, PyAny>> {
    value
        .get_item(key)?
        .ok_or_else(|| invalid(&format!("missing {key}")))
}

fn number(value: &Bound<'_, PyDict>, key: &str, positive: bool) -> PyResult<usize> {
    let raw = required(value, key)?;
    if !raw.is_instance_of::<PyInt>() || raw.is_instance_of::<PyBool>() {
        return Err(invalid("span coordinates must be integers"));
    }
    let number = raw
        .extract::<usize>()
        .map_err(|_| invalid("span coordinate is out of range"))?;
    if positive && number == 0 {
        return Err(invalid("line and column coordinates start at one"));
    }
    Ok(number)
}

fn span(value: &Bound<'_, PyDict>) -> PyResult<Span> {
    let raw = required(value, "span")?;
    let raw = raw
        .cast::<PyDict>()
        .map_err(|_| invalid("span must be an object"))?;
    let start = Position {
        offset: number(raw, "start", false)?,
        line: number(raw, "line", true)?,
        column: number(raw, "column", true)?,
    };
    let end = Position {
        offset: number(raw, "end", false)?,
        line: number(raw, "end_line", true)?,
        column: number(raw, "end_column", true)?,
    };
    if end.offset < start.offset || (end.line, end.column) < (start.line, start.column) {
        return Err(invalid("span ends before it starts"));
    }
    Ok(Span { start, end })
}

struct Symbols<'a> {
    names: BTreeMap<&'a str, usize>,
    nodes: BTreeSet<usize>,
    tokens: BTreeSet<usize>,
}

impl<'a> Symbols<'a> {
    fn new(parser: &'a Parser) -> Self {
        Self {
            names: parser
                .table
                .symbols
                .iter()
                .enumerate()
                .map(|(id, name)| (name.as_str(), id))
                .collect(),
            nodes: parser.table.rules.iter().map(|rule| rule.kind).collect(),
            tokens: parser
                .table
                .terminals
                .iter()
                .map(|terminal| terminal.name)
                .collect(),
        }
    }

    fn decode(&self, root: &Bound<'_, PyAny>) -> PyResult<Value> {
        enum Frame<'py> {
            Visit(Bound<'py, PyAny>, usize),
            Finish {
                kind: usize,
                span: Span,
                count: usize,
            },
        }
        let mut pending = vec![Frame::Visit(root.clone(), 1)];
        let mut decoded = Vec::new();
        while let Some(frame) = pending.pop() {
            match frame {
                Frame::Finish { kind, span, count } => {
                    let children = decoded.split_off(decoded.len() - count);
                    let depth = children
                        .iter()
                        .filter_map(|child| {
                            if let Value::Tree(node) = child {
                                Some(node.depth + 1)
                            } else {
                                None
                            }
                        })
                        .max()
                        .unwrap_or(1);
                    decoded.push(Value::Tree(Node {
                        kind,
                        children,
                        depth,
                        span: Some(span),
                        container: None,
                    }));
                }
                Frame::Visit(raw, depth) => {
                    let value = raw
                        .cast::<PyDict>()
                        .map_err(|_| invalid("CST entries must be objects"))?;
                    let is_token = value.contains("token")?;
                    if is_token == value.contains("node")? {
                        return Err(invalid("CST entry must have exactly one of node or token"));
                    }
                    let key = if is_token { "token" } else { "node" };
                    let name = required(value, key)?
                        .extract::<String>()
                        .map_err(|_| invalid("symbol name must be text"))?;
                    let kind = *self
                        .names
                        .get(name.as_str())
                        .ok_or_else(|| invalid("unknown CST grammar symbol"))?;
                    let at = span(value)?;
                    if is_token {
                        if !self.tokens.contains(&kind) || value.contains("children")? {
                            return Err(invalid("invalid CST token category"));
                        }
                        let text = required(value, "text")?
                            .extract::<String>()
                            .map_err(|_| invalid("token text must be text"))?;
                        decoded.push(Value::Token(Token {
                            kind,
                            text,
                            span: at,
                        }));
                        continue;
                    }
                    if depth > MAX_CST_DEPTH || !self.nodes.contains(&kind) {
                        return Err(invalid("invalid CST node category or depth limit exceeded"));
                    }
                    let children = required(value, "children")?;
                    let children = children
                        .cast::<PyList>()
                        .map_err(|_| invalid("node children must be an array"))?;
                    pending.push(Frame::Finish {
                        kind,
                        span: at,
                        count: children.len(),
                    });
                    for index in (0..children.len()).rev() {
                        pending.push(Frame::Visit(children.get_item(index)?, depth + 1));
                    }
                }
            }
        }
        decoded.pop().ok_or_else(|| invalid("missing CST root"))
    }
}

pub(crate) fn decode_documents(
    py: Python<'_>,
    parser: &Parser,
    supplied: Vec<(String, String)>,
) -> PyResult<Vec<(String, Value)>> {
    let json = py.import("json")?;
    let symbols = Symbols::new(parser);
    let mut documents = Vec::with_capacity(supplied.len());
    let mut seen = BTreeSet::new();
    for (path, serialized) in supplied {
        if path.is_empty() || !seen.insert(garns_resolver::declarations::files::key(&path)) {
            return Err(invalid("empty or duplicate logical document path"));
        }
        let document = json
            .call_method1("loads", (serialized,))
            .map_err(|_| invalid("invalid document JSON"))?;
        let document = document
            .cast::<PyDict>()
            .map_err(|_| invalid("document must be an object"))?;
        if required(document, "schema")?.extract::<String>()? != "garns.cst.v3" {
            return Err(invalid("unsupported CST schema"));
        }
        // Header metadata is checked for shape; the loaded snapshot is the input.
        required(document, "file")?
            .extract::<String>()
            .map_err(|_| invalid("document file must be text"))?;
        let digest = required(document, "source_sha256")?
            .extract::<String>()
            .map_err(|_| invalid("source digest must be text"))?;
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid("invalid source digest"));
        }
        let root = symbols.decode(&required(document, "root")?)?;
        if !matches!(&root, Value::Tree(node) if parser.symbol(node.kind) == "start") {
            return Err(invalid("CST root must be start"));
        }
        documents.push((path, root));
    }
    Ok(documents)
}

#[pyfunction]
#[pyo3(signature = (documents, max_depth=128))]
fn check_documents(
    py: Python<'_>,
    documents: Vec<(String, String)>,
    max_depth: usize,
) -> PyResult<String> {
    if max_depth == 0 {
        return Err(invalid("max_depth must be positive"));
    }
    stack::guard(|| {
        let parser = parser()?;
        let documents = decode_documents(py, parser, documents)?;
        let report =
            py.detach(|| application_report::check_documents(parser, &documents, max_depth));
        serde_json::to_string(&report).map_err(|error| PyRuntimeError::new_err(error.to_string()))
    })
    .unwrap_or_else(|message| Err(PyRuntimeError::new_err(message)))
}

#[pyfunction]
#[pyo3(signature = (documents, entry, max_depth=128))]
fn analyze_documents(
    py: Python<'_>,
    documents: Vec<(String, String)>,
    entry: &str,
    max_depth: usize,
) -> PyResult<String> {
    if max_depth == 0 {
        return Err(invalid("max_depth must be positive"));
    }
    stack::guard(|| {
        let parser = parser()?;
        let documents = decode_documents(py, parser, documents)?;
        let report = py
            .detach(|| application_report::analyze_documents(parser, &documents, entry, max_depth));
        serde_json::to_string(&report).map_err(|error| PyRuntimeError::new_err(error.to_string()))
    })
    .unwrap_or_else(|message| Err(PyRuntimeError::new_err(message)))
}

pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("NATIVE_REPORT_API_VERSION", 1)?;
    module.add_function(wrap_pyfunction!(check_documents, module)?)?;
    module.add_function(wrap_pyfunction!(analyze_documents, module)?)?;
    Ok(())
}
