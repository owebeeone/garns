//! Python handles retain the same immutable Rust arena. No JSON or Python
//! dataclass graph is built to expose a live resolution result.

use std::path::PathBuf;
use std::sync::OnceLock;

use garns_resolver::resolved_graph as graph;
use garns_resolver::stack;
use garns_syntax::Parser;
use pyo3::exceptions::{PyLookupError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

fn guarded<T>(work: impl FnOnce() -> PyResult<T>) -> PyResult<T> {
    stack::guard(work).unwrap_or_else(|message| Err(PyRuntimeError::new_err(message)))
}

fn freeze<'py>(py: Python<'py>, data: Bound<'py, PyDict>) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("types")?
        .getattr("MappingProxyType")?
        .call1((data,))?
        .unbind())
}

fn origin(py: Python<'_>, value: Option<&graph::Origin>) -> PyResult<Py<PyAny>> {
    let Some(value) = value else {
        return Ok(py.None());
    };
    let data = PyDict::new(py);
    data.set_item("file", &value.file)?;
    data.set_item("line", value.line)?;
    data.set_item("column", value.column)?;
    data.set_item("end_line", value.end_line)?;
    data.set_item("end_column", value.end_column)?;
    freeze(py, data)
}

fn graph_error(py: Python<'_>, failure: graph::Error) -> PyErr {
    let error = if failure.code() == "E_INTERNAL" {
        PyRuntimeError::new_err(failure.to_string())
    } else {
        PyValueError::new_err(failure.to_string())
    };
    let attach = || -> PyResult<()> {
        let value = error.value(py);
        value.setattr("code", failure.code())?;
        value.setattr("origin", origin(py, failure.origin())?)?;
        let mut diagnostics = Vec::new();
        for diagnostic in failure.diagnostics() {
            let data = PyDict::new(py);
            data.set_item("code", diagnostic.code)?;
            data.set_item("message", &diagnostic.message)?;
            data.set_item("file", &diagnostic.file)?;
            data.set_item("line", diagnostic.line)?;
            data.set_item("column", diagnostic.column)?;
            let related: Vec<_> = diagnostic
                .related
                .iter()
                .map(|note| {
                    (
                        note.file.clone(),
                        note.line,
                        note.column,
                        note.declaration.clone(),
                    )
                })
                .collect();
            data.set_item("related", PyTuple::new(py, related)?)?;
            diagnostics.push(freeze(py, data)?);
        }
        value.setattr("diagnostics", PyTuple::new(py, diagnostics)?)?;
        Ok(())
    };
    match attach() {
        Ok(()) => error,
        Err(error) => error,
    }
}

#[pyclass(module = "_garns_native", frozen, eq, hash)]
#[derive(PartialEq, Hash)]
pub struct NativeGraphIdentity {
    inner: graph::Identity,
}

#[pyclass(module = "_garns_native", frozen, subclass)]
pub struct NativeGraphDeclaration {
    inner: graph::Declaration,
}

#[pymethods]
impl NativeGraphDeclaration {
    #[getter]
    fn identity(&self) -> NativeGraphIdentity {
        NativeGraphIdentity {
            inner: self.inner.identity(),
        }
    }

    #[getter]
    fn name(&self) -> &str {
        self.inner.name()
    }

    #[getter]
    fn kind(&self) -> &str {
        if self.inner.kind().as_str() == "parameter" && self.inner.declared_type().is_some() {
            "local"
        } else {
            self.inner.kind().as_str()
        }
    }

    #[getter]
    fn path<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.inner.path())
    }

    #[getter]
    fn origin(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        origin(py, self.inner.origin())
    }

    #[getter]
    fn bindings<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let pairs = self
            .inner
            .bindings()
            .map(|(formal, actual)| Ok((declaration(py, formal)?, argument(py, actual)?)))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, pairs)
    }

    #[getter]
    fn arguments<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let values = self
            .inner
            .arguments()
            .map(|value| argument(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    #[getter]
    fn template_requirements<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let requirements = self
            .inner
            .template_requirements()
            .map(|inner| Py::new(py, NativeGraphRequirement { inner }))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, requirements)
    }

    #[getter]
    fn target_scopes<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let scopes = self
            .inner
            .target_scopes()
            .map(|inner| Py::new(py, NativeGraphTargetAttachment { inner }))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, scopes)
    }

    #[getter]
    fn alias_target(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        if let Some(target) = self.inner.alias_target() {
            return declaration(py, target).map(Some);
        }
        self.inner
            .alias_value()
            .map(|value| constant(py, value.constant()))
            .transpose()
    }

    #[getter]
    fn constant_value(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        self.inner
            .constant_value()
            .map(|value| constant(py, value.constant()))
            .transpose()
    }
}

#[pyclass(module = "_garns_native", frozen, extends = NativeGraphDeclaration)]
pub struct NativeGraphType;

#[pymethods]
impl NativeGraphType {
    #[getter]
    fn base_type(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        this.into_super()
            .inner
            .base_type()
            .map(|value| declaration(py, value))
            .transpose()
    }

    #[getter]
    fn requires<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .requires()
            .unwrap()
            .map(|value| expression(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    fn fields<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let fields = parent
            .inner
            .fields()
            .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: type view is not a type"))?;
        let values = fields
            .map(|field| declaration(py, field))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
}

#[pyclass(module = "_garns_native", frozen, extends = NativeGraphDeclaration)]
pub struct NativeGraphField;

#[pymethods]
impl NativeGraphField {
    #[getter]
    fn default_expression(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        this.into_super()
            .inner
            .default_expression()
            .map(|value| expression(py, value))
            .transpose()
    }
    #[getter]
    fn default_expressions<'py>(
        this: PyRef<'_, Self>,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .default_expressions()
            .map(|value| expression(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
    #[getter]
    fn policy_expressions<'py>(
        this: PyRef<'_, Self>,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .policy_expressions()
            .map(|value| expression(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
    #[getter]
    fn declared_type(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let parent = this.into_super();
        let ty = parent
            .inner
            .declared_type()
            .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: field has no declared type"))?;
        declaration(py, ty)
    }
}

#[pyclass(module = "_garns_native", frozen, extends = NativeGraphDeclaration)]
pub struct NativeGraphResource;

#[pymethods]
impl NativeGraphResource {
    #[getter]
    fn row_type(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        this.into_super()
            .inner
            .row_type()
            .map(|value| declaration(py, value))
            .transpose()
    }

    fn fields<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let fields = parent
            .inner
            .resource_fields()
            .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: resource has no field view"))?;
        let values = fields
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    #[getter]
    fn identity_paths<'py>(
        this: PyRef<'py, Self>,
        py: Python<'py>,
    ) -> PyResult<Option<Bound<'py, PyTuple>>> {
        let parent = this.into_super();
        parent
            .inner
            .identity_paths()
            .map(|paths| {
                let values = paths
                    .iter()
                    .map(|path| PyTuple::new(py, path))
                    .collect::<PyResult<Vec<_>>>()?;
                PyTuple::new(py, values)
            })
            .transpose()
    }

    #[getter]
    fn target_name(this: PyRef<'_, Self>) -> Option<NativeGraphTargetAttachment> {
        this.into_super()
            .inner
            .target_name()
            .map(|inner| NativeGraphTargetAttachment { inner })
    }

    fn constraints<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .constraints()
            .unwrap()
            .map(|value| syntax_view(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
}

#[pyclass(module = "_garns_native", frozen)]
pub struct NativeGraphRequirement {
    inner: graph::Requirement,
}
#[pymethods]
impl NativeGraphRequirement {
    #[getter]
    fn role(&self) -> &'static str {
        self.inner.role()
    }
    #[getter]
    fn expression(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        expression(py, self.inner.expression())
    }
    #[getter]
    fn origin(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        origin(py, self.inner.origin())
    }
}
#[pyclass(module = "_garns_native", frozen)]
pub struct NativeGraphTargetAttachment {
    inner: graph::TargetAttachment,
}
#[pymethods]
impl NativeGraphTargetAttachment {
    #[getter]
    fn module(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        declaration(py, self.inner.module())
    }
    #[getter]
    fn owner_path<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.inner.owner_path())
    }
    #[getter]
    fn origin(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        origin(py, self.inner.origin())
    }
}
#[pyclass(module="_garns_native",frozen,extends=NativeGraphDeclaration)]
pub struct NativeGraphConcept;
#[pymethods]
impl NativeGraphConcept {
    #[getter]
    fn condition(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        expression(py, this.into_super().inner.condition().unwrap())
    }
}

#[pyclass(module = "_garns_native", frozen, extends = NativeGraphDeclaration)]
pub struct NativeGraphCallable;
#[pymethods]
impl NativeGraphCallable {
    #[getter]
    fn parameters<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .parameters()
            .unwrap()
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
    #[getter]
    fn body(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        this.into_super()
            .inner
            .body()
            .map(|value| expression(py, value))
            .transpose()
    }
    #[getter]
    fn implementation_kind(this: PyRef<'_, Self>) -> &'static str {
        this.into_super().inner.implementation_kind().unwrap()
    }
}
#[pyclass(module = "_garns_native", frozen, subclass)]
pub struct NativeGraphExpression {
    inner: graph::Expression,
}
#[pymethods]
impl NativeGraphExpression {
    #[getter]
    fn identity(&self) -> NativeGraphIdentity {
        NativeGraphIdentity {
            inner: self.inner.identity(),
        }
    }
    #[getter]
    fn syntax_kind(&self) -> &str {
        self.inner.syntax_kind()
    }
    #[getter]
    fn children<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            self.inner
                .children()
                .map(|value| expression(py, value))
                .collect::<PyResult<Vec<_>>>()?,
        )
    }
    #[getter]
    fn result_type(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        self.inner
            .result_type()
            .map(|value| declaration(py, value))
            .transpose()
    }
    #[getter]
    fn syntax(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        syntax_view(py, self.inner.syntax())
    }
    fn accept(&self, py: Python<'_>, visitor: Py<PyAny>) -> PyResult<Py<PyAny>> {
        let method = match self.inner.view() {
            "name" => "visit_name",
            "call" => "visit_call",
            "concept_application" => "visit_concept_application",
            "literal" => "visit_literal",
            "validation_input" => "visit_validation_input",
            _ => "visit_expression",
        };
        Ok(visitor
            .bind(py)
            .call_method1(method, (expression(py, self.inner.clone())?,))?
            .unbind())
    }
}
#[pyclass(module = "_garns_native", frozen, extends = NativeGraphExpression)]
pub struct NativeGraphNameExpression;
#[pymethods]
impl NativeGraphNameExpression {
    #[getter]
    fn referenced_declaration(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        declaration(
            py,
            this.into_super().inner.referenced_declaration().unwrap(),
        )
    }
}
#[pyclass(module = "_garns_native", frozen, extends = NativeGraphExpression)]
pub struct NativeGraphCallExpression;
#[pymethods]
impl NativeGraphCallExpression {
    #[getter]
    fn callee(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        declaration(py, this.into_super().inner.callee().unwrap())
    }
    #[getter]
    fn arguments<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .arguments()
            .map(|(label, value)| Ok((label.map(str::to_owned), expression(py, value)?)))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
}
#[pyclass(module = "_garns_native", frozen, extends = NativeGraphExpression)]
pub struct NativeGraphConceptApplicationExpression;
#[pymethods]
impl NativeGraphConceptApplicationExpression {
    #[getter]
    fn concept(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        declaration(py, this.into_super().inner.concept().unwrap())
    }
    #[getter]
    fn arguments<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .concept_arguments()
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }
}
#[pyclass(module = "_garns_native", frozen, extends = NativeGraphExpression)]
pub struct NativeGraphLiteralExpression;
#[pymethods]
impl NativeGraphLiteralExpression {
    #[getter]
    fn value(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let parent = this.into_super();
        if let Some(value) = parent.inner.runtime_literal() {
            return runtime_literal_value(py, value);
        }
        literal_value(
            py,
            parent
                .inner
                .value()
                .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: literal has no value edge"))?,
        )
    }
}
#[pyclass(module="_garns_native",frozen,extends=NativeGraphExpression)]
pub struct NativeGraphValidationInputExpression;
#[pymethods]
impl NativeGraphValidationInputExpression {
    #[getter]
    fn validation_owner(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        declaration(py, this.into_super().inner.validation_owner().unwrap())
    }
}

fn expression(py: Python<'_>, value: graph::Expression) -> PyResult<Py<PyAny>> {
    Ok(match value.view() {
        "validation_input" => Py::new(
            py,
            (
                NativeGraphValidationInputExpression,
                NativeGraphExpression { inner: value },
            ),
        )?
        .into_any(),
        "name" => Py::new(
            py,
            (
                NativeGraphNameExpression,
                NativeGraphExpression { inner: value },
            ),
        )?
        .into_any(),
        "call" => Py::new(
            py,
            (
                NativeGraphCallExpression,
                NativeGraphExpression { inner: value },
            ),
        )?
        .into_any(),
        "concept_application" => Py::new(
            py,
            (
                NativeGraphConceptApplicationExpression,
                NativeGraphExpression { inner: value },
            ),
        )?
        .into_any(),
        "literal" => Py::new(
            py,
            (
                NativeGraphLiteralExpression,
                NativeGraphExpression { inner: value },
            ),
        )?
        .into_any(),
        _ => Py::new(py, NativeGraphExpression { inner: value })?.into_any(),
    })
}
fn syntax_view(py: Python<'_>, value: graph::Syntax) -> PyResult<Py<PyAny>> {
    let data = PyDict::new(py);
    if let Some(text) = value.text() {
        data.set_item("token", value.kind())?;
        data.set_item("text", text)?;
    } else {
        data.set_item("node", value.kind())?;
        let children = value
            .children()
            .map(|child| syntax_view(py, child))
            .collect::<PyResult<Vec<_>>>()?;
        data.set_item("children", PyTuple::new(py, children)?)?;
    }
    if let Some(position) = value.origin() {
        data.set_item("span", origin(py, Some(position))?)?;
    }
    freeze(py, data)
}

#[pyclass(module = "_garns_native", frozen, extends = NativeGraphDeclaration)]
pub struct NativeGraphWorld;

#[pymethods]
impl NativeGraphWorld {
    fn declarations<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let members = parent
            .inner
            .declarations()
            .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: world has no inventory"))?;
        let values = members
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    fn resources<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let members = parent
            .inner
            .declarations()
            .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: world has no inventory"))?;
        let values = members
            .filter(|value| value.resource_fields().is_some())
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    fn callables<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .declarations()
            .unwrap()
            .filter(|value| value.parameters().is_some())
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    fn find(
        this: PyRef<'_, Self>,
        py: Python<'_>,
        path_components: Vec<String>,
    ) -> PyResult<Py<PyAny>> {
        if path_components.is_empty() || path_components.iter().any(|part| part.is_empty()) {
            return Err(pyo3::exceptions::PyTypeError::new_err(
                "lookup requires nonempty name components",
            ));
        }
        let parent = this.into_super();
        let found = parent
            .inner
            .lookup_path(&path_components)
            .map_err(|failure| {
                let error = if failure.unsupported() {
                    pyo3::exceptions::PyNotImplementedError::new_err(failure.to_string())
                } else {
                    PyLookupError::new_err(failure.to_string())
                };
                if let Err(attach) = error.value(py).setattr("code", failure.code()) {
                    return attach;
                }
                error
            })?
            .ok_or_else(|| PyLookupError::new_err("world has no declaration at this path"))?;
        declaration(py, found)
    }
}

fn diagnostic_view(py: Python<'_>, diagnostic: &graph::GraphDiagnostic) -> PyResult<Py<PyAny>> {
    let data = PyDict::new(py);
    data.set_item("severity", "error")?;
    data.set_item("code", &diagnostic.code)?;
    data.set_item("message", &diagnostic.message)?;
    data.set_item("origin", origin(py, diagnostic.origin.as_ref())?)?;
    let mut related = Vec::new();
    for note in &diagnostic.related {
        let data = PyDict::new(py);
        data.set_item("message", &note.message)?;
        data.set_item("origin", origin(py, note.origin.as_ref())?)?;
        related.push(freeze(py, data)?);
    }
    data.set_item("related", PyTuple::new(py, related)?)?;
    freeze(py, data)
}

fn argument(py: Python<'_>, value: graph::ArgumentView) -> PyResult<Py<PyAny>> {
    enum Frame {
        Visit(graph::ArgumentView),
        Pack(usize),
    }
    let mut stack = vec![Frame::Visit(value)];
    let mut values = Vec::new();
    while let Some(frame) = stack.pop() {
        match frame {
            Frame::Visit(value) => {
                if let Some(declared) = value.declaration() {
                    values.push(declaration(py, declared)?);
                } else if let Some(value) = value.value() {
                    values.push(constant(py, value.constant())?);
                } else if let Some(items) = value.items() {
                    let items: Vec<_> = items.collect();
                    stack.push(Frame::Pack(items.len()));
                    stack.extend(items.into_iter().rev().map(Frame::Visit));
                } else {
                    return Err(PyRuntimeError::new_err(
                        "E_INTERNAL: invalid graph argument",
                    ));
                }
            }
            Frame::Pack(length) => {
                let items = values.split_off(values.len() - length);
                values.push(PyTuple::new(py, items)?.into_any().unbind());
            }
        }
    }
    values
        .pop()
        .ok_or_else(|| PyRuntimeError::new_err("E_INTERNAL: missing graph argument"))
}

// LiteralExpression.value follows the existing consumer API; alias constants
// intentionally retain the separate typed garns.values wrapper contract.
fn runtime_literal_value(py: Python<'_>, value: &graph::RuntimeLiteral) -> PyResult<Py<PyAny>> {
    match value {
        graph::RuntimeLiteral::Null => Ok(py.None()),
        graph::RuntimeLiteral::Decimal {
            negative,
            coefficient,
            exponent,
        } => {
            // Constructing from the exact tuple's scientific spelling avoids
            // float/context arithmetic and CPython's integer digit limit. It
            // retains Decimal's existing lazy InvalidOperation for huge exponents.
            let spelling = format!(
                "{}{coefficient}E{exponent}",
                if *negative { "-" } else { "" }
            );
            Ok(py
                .import("decimal")?
                .getattr("Decimal")?
                .call1((spelling,))?
                .unbind())
        }
    }
}

fn literal_value(py: Python<'_>, value: &graph::Constant) -> PyResult<Py<PyAny>> {
    match value {
        graph::Constant::Integer(value) => Ok(py
            .import("decimal")?
            .getattr("Decimal")?
            .call1((value.to_string(),))?
            .unbind()),
        graph::Constant::Boolean(value) => {
            Ok((*value).into_pyobject(py)?.to_owned().into_any().unbind())
        }
        graph::Constant::Text(value) => Ok(value.as_str().into_pyobject(py)?.into_any().unbind()),
        graph::Constant::List(_) => Err(PyValueError::new_err(
            "E_GRAPH_UNSUPPORTED: list literals are not yet published",
        )),
    }
}

fn constant(py: Python<'_>, value: &graph::Constant) -> PyResult<Py<PyAny>> {
    let types = py.import("garns.values")?;
    match value {
        graph::Constant::Integer(value) => {
            // Hex conversion avoids CPython's configurable decimal digit limit.
            let integer = py
                .import("builtins")?
                .getattr("int")?
                .call1((value.to_str_radix(16), 16))?;
            Ok(types.getattr("IntegerValue")?.call1((integer,))?.unbind())
        }
        graph::Constant::Boolean(value) => {
            Ok(types.getattr("BooleanValue")?.call1((*value,))?.unbind())
        }
        graph::Constant::Text(value) => Ok(types
            .getattr("StringValue")?
            .call1((value.as_str(),))?
            .unbind()),
        graph::Constant::List(_) => Err(PyValueError::new_err(
            "E_GRAPH_UNSUPPORTED: list values are not yet published",
        )),
    }
}

fn declaration(py: Python<'_>, value: graph::Declaration) -> PyResult<Py<PyAny>> {
    if value.declarations().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphWorld, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.condition().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphConcept, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.parameters().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphCallable, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.resource_fields().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphResource, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.fields().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphType, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.declared_type().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphField, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else {
        Ok(Py::new(py, NativeGraphDeclaration { inner: value })?.into_any())
    }
}

#[pyclass(module = "_garns_native", frozen)]
pub struct NativeGraphRoot {
    inner: graph::RootView,
}

#[pymethods]
impl NativeGraphRoot {
    #[getter]
    fn role(&self) -> &str {
        self.inner.role()
    }

    #[getter]
    fn state(&self) -> &str {
        self.inner.state()
    }

    #[getter]
    fn diagnostics<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let values = self
            .inner
            .diagnostics()
            .map(|diagnostic| diagnostic_view(py, diagnostic))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    #[getter]
    fn generic_dependencies<'py>(&self, py: Python<'py>) -> Bound<'py, PyTuple> {
        PyTuple::empty(py)
    }

    #[getter]
    fn file(&self) -> &str {
        &self.inner.request().file
    }

    #[getter]
    fn selector<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, &self.inner.request().selector)
    }

    #[getter]
    fn declaration(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        self.inner
            .declaration()
            .map(|value| declaration(py, value))
            .transpose()
    }
}

#[pyclass(module = "_garns_native", frozen)]
pub struct NativeResolvedGraph {
    inner: graph::ResolvedGraph,
}

#[pymethods]
impl NativeResolvedGraph {
    #[getter]
    fn state(&self) -> &str {
        self.inner.state()
    }

    #[getter]
    fn diagnostics<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let values = self
            .inner
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic_view(py, diagnostic))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

    fn roots<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            self.inner.roots().map(|inner| NativeGraphRoot { inner }),
        )
    }

    fn worlds<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let worlds = self
            .inner
            .worlds()
            .map(|value| declaration(py, value))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, worlds)
    }

    fn world(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        let mut worlds = self.inner.worlds().filter(|world| world.name() == name);
        let first = worlds.next();
        let count = usize::from(first.is_some()) + worlds.count();
        if count != 1 {
            return Err(PyLookupError::new_err(format!(
                "expected one world named {name:?}; found {count}"
            )));
        }
        declaration(py, first.unwrap())
    }

    #[getter]
    fn node_count(&self) -> usize {
        self.inner.node_count()
    }

    fn to_json(&self, py: Python<'_>) -> PyResult<String> {
        guarded(|| {
            py.detach(|| self.inner.to_json())
                .map_err(|e| graph_error(py, e))
        })
    }

    fn write_json(&self, py: Python<'_>, path: PathBuf) -> PyResult<()> {
        guarded(|| {
            let text = py
                .detach(|| self.inner.to_json())
                .map_err(|e| graph_error(py, e))?;
            py.detach(|| std::fs::write(path, text))?;
            Ok(())
        })
    }

    fn route_audit<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let result = PyDict::new(py);
        let audit = self.inner.route_audit();
        result.set_item("root", &audit.root)?;
        result.set_item("in_task", &audit.in_task)?;
        result.set_item("scheduler", &audit.scheduler)?;
        result.set_item("helpers", &audit.helpers)?;
        Ok(result)
    }
}

fn source_parser() -> PyResult<&'static Parser> {
    static PARSER: OnceLock<Result<Parser, String>> = OnceLock::new();
    PARSER
        .get_or_init(Parser::embedded)
        .as_ref()
        .map_err(|error| PyRuntimeError::new_err(error.clone()))
}

#[pyfunction]
#[pyo3(signature = (files, roots, max_depth=128))]
pub fn resolve_graph_sources(
    py: Python<'_>,
    files: Vec<(String, String)>,
    roots: Vec<(String, Vec<String>)>,
    max_depth: usize,
) -> PyResult<NativeResolvedGraph> {
    guarded(|| {
        let parser = source_parser()?;
        let roots: Vec<_> = roots
            .into_iter()
            .map(|(file, selector)| graph::RootRequest { file, selector })
            .collect();
        let inner = py
            .detach(|| graph::resolve_program(parser, &files, &roots, max_depth))
            .map_err(|e| graph_error(py, e))?;
        Ok(NativeResolvedGraph { inner })
    })
}

/// Native root discovery for the supported library publication surface.
#[pyfunction]
#[pyo3(signature = (files, max_depth=128))]
pub fn resolve_library_sources(
    py: Python<'_>,
    files: Vec<(String, String)>,
    max_depth: usize,
) -> PyResult<NativeResolvedGraph> {
    guarded(|| {
        let parser = source_parser()?;
        let inner = py
            .detach(|| graph::resolve_library_program(parser, &files, max_depth))
            .map_err(|error| graph_error(py, error))?;
        Ok(NativeResolvedGraph { inner })
    })
}

/// Select conventional consumers and publish supported application worlds.
#[pyfunction]
#[pyo3(signature = (files, entry, max_depth=128))]
pub fn resolve_application_sources(
    py: Python<'_>,
    files: Vec<(String, String)>,
    entry: String,
    max_depth: usize,
) -> PyResult<NativeResolvedGraph> {
    guarded(|| {
        let parser = source_parser()?;
        let inner = py
            .detach(|| graph::resolve_application_program(parser, &files, &entry, max_depth))
            .map_err(|error| graph_error(py, error))?;
        Ok(NativeResolvedGraph { inner })
    })
}

#[pyfunction]
#[pyo3(signature = (documents, entry, max_depth=128))]
pub fn resolve_application_documents(
    py: Python<'_>,
    documents: Vec<(String, String)>,
    entry: String,
    max_depth: usize,
) -> PyResult<NativeResolvedGraph> {
    guarded(|| {
        let parser = source_parser()?;
        let documents = crate::application_reports::decode_documents(py, parser, documents)?;
        let inner = py
            .detach(|| graph::resolve_application_documents(parser, &documents, &entry, max_depth))
            .map_err(|error| graph_error(py, error))?;
        Ok(NativeResolvedGraph { inner })
    })
}

#[pyfunction]
pub fn import_graph_json(py: Python<'_>, text: &str) -> PyResult<NativeResolvedGraph> {
    guarded(|| {
        let inner = py
            .detach(|| graph::ResolvedGraph::from_json(text))
            .map_err(|e| graph_error(py, e))?;
        Ok(NativeResolvedGraph { inner })
    })
}

#[pyfunction]
pub fn read_graph_json(py: Python<'_>, path: PathBuf) -> PyResult<NativeResolvedGraph> {
    guarded(|| {
        let text = py.detach(|| std::fs::read_to_string(path))?;
        import_graph_json(py, &text)
    })
}

pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<NativeGraphRequirement>()?;
    module.add_class::<NativeGraphConcept>()?;
    module.add_class::<NativeGraphTargetAttachment>()?;
    module.add_class::<NativeGraphValidationInputExpression>()?;
    module.add_class::<NativeGraphCallable>()?;
    module.add_class::<NativeGraphExpression>()?;
    module.add_class::<NativeGraphNameExpression>()?;
    module.add_class::<NativeGraphCallExpression>()?;
    module.add_class::<NativeGraphConceptApplicationExpression>()?;
    module.add_class::<NativeGraphLiteralExpression>()?;
    module.add_class::<NativeGraphIdentity>()?;
    module.add_class::<NativeGraphDeclaration>()?;
    module.add_class::<NativeGraphType>()?;
    module.add_class::<NativeGraphField>()?;
    module.add_class::<NativeGraphWorld>()?;
    module.add_class::<NativeGraphResource>()?;
    module.add_class::<NativeGraphRoot>()?;
    module.add_class::<NativeResolvedGraph>()?;
    module.add_function(wrap_pyfunction!(resolve_graph_sources, module)?)?;
    module.add_function(wrap_pyfunction!(resolve_library_sources, module)?)?;
    module.add_function(wrap_pyfunction!(resolve_application_sources, module)?)?;
    module.add_function(wrap_pyfunction!(resolve_application_documents, module)?)?;
    module.add_function(wrap_pyfunction!(import_graph_json, module)?)?;
    module.add_function(wrap_pyfunction!(read_graph_json, module)?)?;
    module.add("RESOLVED_GRAPH_API_VERSION", 2)?;
    Ok(())
}
