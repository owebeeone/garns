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
        self.inner.kind().as_str()
    }

    #[getter]
    fn path<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.inner.path())
    }

    #[getter]
    fn origin(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        positioned(py, self.inner.origin(), self.inner.start())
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
        let cls = py
            .import("garns.resolved_graph._expressions")?
            .getattr("Requirement")?;
        let mut values = vec![];
        for (role, origin, expr) in self.inner.requirements() {
            let start = origin.start;
            values.push(cls.call1((
                role,
                expression(py, &self.inner, expr)?,
                positioned(py, Some(origin), start)?,
            ))?);
        }
        PyTuple::new(py, values)
    }

    #[getter]
    fn target_scopes<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            self.inner
                .target_scopes()
                .map(|link| attachment(py, link))
                .collect::<PyResult<Vec<_>>>()?,
        )
    }

    #[getter]
    fn alias_target(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        if let Some(target) = self.inner.alias_target() {
            return declaration(py, target).map(Some);
        }
        if self.inner.in_application()
            && let Some(v) = self.inner.alias_value()
        {
            return Ok(Some(constant_reference(py, v)?));
        }
        self.inner
            .alias_value()
            .map(|value| constant(py, value.constant()))
            .transpose()
    }

    #[getter]
    fn constant_value(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        if let Some(value) = self.inner.result_value() {
            return Ok(Some(constant(py, value.constant())?));
        }
        self.inner
            .alias_value()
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
            .map(|v| declaration(py, v))
            .transpose()
    }

    #[getter]
    fn rules<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        PyTuple::new(
            py,
            parent
                .inner
                .rules()
                .iter()
                .map(|tree| expression(py, &parent.inner, tree))
                .collect::<PyResult<Vec<_>>>()?,
        )
    }

    #[getter]
    fn requires<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        PyTuple::new(
            py,
            parent
                .inner
                .requires()
                .iter()
                .map(|tree| expression(py, &parent.inner, tree))
                .collect::<PyResult<Vec<_>>>()?,
        )
    }

    fn variants<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent.inner.variants().into_iter().flatten()
            .map(|variant| declaration(py, variant))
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
    fn relationship_target(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        this.into_super()
            .inner
            .relationship_target()
            .map(|target| declaration(py, target))
            .transpose()
    }

    #[getter]
    fn inverse(this: PyRef<'_, Self>) -> Option<String> {
        this.into_super().inner.inverse().map(str::to_owned)
    }

    #[getter]
    fn deletion(this: PyRef<'_, Self>) -> Option<String> {
        this.into_super().inner.deletion().map(str::to_owned)
    }

    #[getter]
    fn relationship_optional(this: PyRef<'_, Self>) -> bool {
        this.into_super().inner.relationship_optional()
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
    fn inverse_fields<'py>(
        this: PyRef<'py, Self>,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let values = parent
            .inner
            .inverse_fields()
            .map(|field| declaration(py, field))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, values)
    }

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
    fn target_name(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        this.into_super()
            .inner
            .target_name()
            .map(|link| attachment(py, link))
            .transpose()
    }

    fn constraints<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let parent = this.into_super();
        let items = parent
            .inner
            .constraints()
            .ok_or_else(|| PyRuntimeError::new_err("resource view missing"))?;
        let views = items
            .iter()
            .map(|s| syntax_view(py, s))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, views)
    }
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
        let members = parent
            .inner
            .declarations()
            .ok_or_else(|| PyValueError::new_err("expected world"))?;
        PyTuple::new(
            py,
            members
                .filter(|v| v.is_callable())
                .map(|v| declaration(py, v))
                .collect::<PyResult<Vec<_>>>()?,
        )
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
            .find(&path_components)
            .ok_or_else(|| PyLookupError::new_err("world has no declaration at this path"))?;
        declaration(py, found)
    }
}

fn attachment(
    py: Python<'_>,
    (module, path, at): (graph::Declaration, &[String], &graph::Origin),
) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("garns.resolved_graph.native")?
        .getattr("Attachment")?
        .call1((
            declaration(py, module)?,
            PyTuple::new(py, path)?,
            positioned(py, Some(at), at.start)?,
        ))?
        .unbind())
}

fn positioned(
    py: Python<'_>,
    at: Option<&graph::Origin>,
    start: Option<usize>,
) -> PyResult<Py<PyAny>> {
    let location = origin(py, at)?;
    let Some(offset) = start else {
        return Ok(location);
    };
    if at.is_none() {
        return Ok(location);
    }
    let data = location
        .bind(py)
        .call_method0("copy")?
        .cast_into::<PyDict>()?;
    data.set_item("start", offset)?;
    freeze(py, data)
}

fn expression(
    py: Python<'_>,
    owner: &graph::Declaration,
    tree: &graph::Expression,
) -> PyResult<Py<PyAny>> {
    let classes = py.import("garns.resolved_graph._expressions")?;
    let syntax = syntax_view(py, &tree.syntax)?;
    fn view(
        py: Python<'_>,
        classes: &Bound<'_, PyModule>,
        owner: &graph::Declaration,
        syntax: Py<PyAny>,
        part: &graph::Expr,
    ) -> PyResult<Py<PyAny>> {
        let mut children = vec![];
        let mut items = part.children.iter();
        for child in syntax.bind(py).get_item("children")?.try_iter()? {
            let child = child?;
            if child.contains("node")? {
                let item = items
                    .next()
                    .ok_or_else(|| PyValueError::new_err("missing expression child"))?;
                children.push(view(py, classes, owner, child.unbind(), item)?);
            }
        }
        let children = PyTuple::new(py, children)?;
        let target = |id| declaration(py, owner.related(id));
        let ty = part.ty.map(target).transpose()?;
        use graph::Link;
        let (kind, linked) = match &part.link {
            Link::Structural if !part.arithmetic.is_empty() => {
                let mut steps = Vec::with_capacity(part.arithmetic.len());
                let step_class = classes.getattr("ArithmeticStep")?;
                for step in &part.arithmetic {
                    steps.push(step_class.call1((
                        &step.token, target(step.left)?, target(step.right)?,
                        target(step.result)?, step.check_result,
                    ))?);
                }
                return Ok(classes.getattr("Arithmetic")?
                    .call1((syntax, children, ty, PyTuple::new(py, steps)?))?.unbind());
            }
            Link::Structural => {
                let is_committed = syntax.bind(py).get_item("node")?.extract::<String>()? == "operation_section"
                    && syntax.bind(py).get_item("children")?.get_item(0)?.get_item("token")
                        .and_then(|t| t.extract::<String>()).is_ok_and(|s| s == "KW_AFTER_COMMIT");
                return Ok(classes
                    .getattr(if is_committed { "AfterCommit" } else { "Expression" })?
                    .call1((syntax, children, ty))?
                    .unbind());
            }
            Link::Call(id, paths) => {
                let mut args = vec![];
                for (label, indices) in paths {
                    let mut v = children.clone().into_any();
                    for (pos, &index) in indices.iter().enumerate() {
                        if pos > 0 {
                            v = v.getattr("children")?;
                        }
                        v = v.get_item(index)?;
                    }
                    args.push((label, v));
                }
                return Ok(classes
                    .getattr("Call")?
                    .call1((syntax, children, ty, target(*id)?, PyTuple::new(py, args)?))?
                    .unbind());
            }
            Link::Input(id) => ("Input", target(*id)?),
            Link::Concept(id) => ("ConceptUse", target(*id)?),
            Link::Name(id) => ("Name", target(*id)?),
            Link::Value(id) => ("Name", constant_reference(py, owner.value_view(*id))?),
            Link::Literal(id) => (
                "Literal",
                constant(py, owner.value_view(*id).constant())?.getattr(py, "value")?,
            ),
        };
        Ok(classes
            .getattr(kind)?
            .call1((syntax, children, ty, linked))?
            .unbind())
    }
    view(py, &classes, owner, syntax, &tree.root)
}

#[pyclass(module="_garns_native",frozen,extends=NativeGraphDeclaration)]
pub struct NativeGraphRelation;

#[pymethods]
impl NativeGraphRelation {
    #[getter]
    fn row_type(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
        declaration(
            py,
            this.into_super()
                .inner
                .relation_row()
                .ok_or_else(|| PyValueError::new_err("missing relation row"))?,
        )
    }
    #[getter]
    fn body(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        let parent = this.into_super();
        parent
            .inner
            .body()
            .map(|b| expression(py, &parent.inner, b))
            .transpose()
    }
    #[getter]
    fn keys<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            this.into_super()
                .inner
                .keys()
                .iter()
                .map(|s| syntax_view(py, s))
                .collect::<PyResult<Vec<_>>>()?,
        )
    }
}

#[pyclass(module="_garns_native",frozen,extends=NativeGraphDeclaration)]
pub struct NativeGraphCallable;

#[pymethods]
impl NativeGraphCallable {
    #[getter]
    fn body(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        let parent = this.into_super();
        parent
            .inner
            .body()
            .map(|b| expression(py, &parent.inner, b))
            .transpose()
    }
    #[getter]
    fn implementation_kind(this: PyRef<'_, Self>) -> &'static str {
        let p = this.into_super();
        if p.inner.kind().as_str() == "builtin_function" {
            "builtin"
        } else if p.inner.body().is_some() {
            "garns"
        } else {
            "external"
        }
    }
    #[getter]
    fn parameters<'py>(this: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(
            py,
            this.into_super()
                .inner
                .parameters()
                .map(|v| declaration(py, v))
                .collect::<PyResult<Vec<_>>>()?,
        )
    }
}

#[pyclass(module="_garns_native",frozen,extends=NativeGraphDeclaration)]
pub struct NativeGraphConcept;
#[pymethods]
impl NativeGraphConcept {
    #[getter]
    fn condition(this: PyRef<'_, Self>, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        let parent = this.into_super();
        parent
            .inner
            .body()
            .map(|b| expression(py, &parent.inner, b))
            .transpose()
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
                    values.push(constant_reference(py, value)?);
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

fn constant_reference(py: Python<'_>, value: graph::ValueView) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("garns.resolved_graph.native")?
        .getattr("ConstantReference")?
        .call1((
            NativeGraphIdentity {
                inner: value.identity(),
            },
            constant(py, value.constant())?,
        ))?
        .unbind())
}

fn constant(py: Python<'_>, value: &graph::Constant) -> PyResult<Py<PyAny>> {
    let types = py.import("garns.constant_types")?;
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
        graph::Constant::List(list) => {
            let ty = list.element();
            let kind = match ty.scalar {
                graph::Scalar::Integer => "INTEGER",
                graph::Scalar::Boolean => "BOOLEAN",
                graph::Scalar::Text => "STRING",
            };
            let mut element = types.getattr("ValueKind")?.getattr(kind)?.unbind();
            for _ in 0..ty.lists {
                element = ("list", element).into_pyobject(py)?.into_any().unbind();
            }
            let items = list
                .items()
                .iter()
                .map(|v| constant(py, v))
                .collect::<PyResult<Vec<_>>>()?;
            Ok(types
                .getattr("ListValue")?
                .call1((element, PyTuple::new(py, items)?))?
                .unbind())
        }
    }
}

fn declaration(py: Python<'_>, value: graph::Declaration) -> PyResult<Py<PyAny>> {
    if value.relation_row().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphRelation, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.is_callable() {
        Ok(Py::new(
            py,
            (NativeGraphCallable, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.kind().as_str() == "concept" {
        Ok(Py::new(
            py,
            (NativeGraphConcept, NativeGraphDeclaration { inner: value }),
        )?
        .into_any())
    } else if value.declarations().is_some() {
        Ok(Py::new(
            py,
            (NativeGraphWorld, NativeGraphDeclaration { inner: value }),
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

/// Opaque syntax snapshot. Only the native parser can construct one.
#[pyclass(module = "_garns_native", frozen)]
struct NativeApplicationDocuments {
    inner: graph::ApplicationDocuments<'static>,
}

// CPython limits decimal string conversion. Decimal accepts arbitrary
// length and int(Decimal(...)) is exact without process-wide policy changes.
#[pyfunction]
fn report_integer(py: Python<'_>, text: &str) -> PyResult<Py<PyAny>> {
    if text.len() < 640 {
        return Ok(py
            .import("builtins")?
            .getattr("int")?
            .call1((text,))?
            .unbind());
    }
    let decimal = py.import("decimal")?.getattr("Decimal")?.call1((text,))?;
    Ok(py
        .import("builtins")?
        .getattr("int")?
        .call1((decimal,))?
        .unbind())
}

fn report_object(py: Python<'_>, report: serde_json::Value) -> PyResult<Py<PyAny>> {
    let kwargs = PyDict::new(py);
    kwargs.set_item("parse_int", wrap_pyfunction!(report_integer, py)?)?;
    Ok(py
        .import("json")?
        .call_method("loads", (report.to_string(),), Some(&kwargs))?
        .unbind())
}

#[pymethods]
impl NativeApplicationDocuments {
    #[pyo3(signature = (entry, max_depth=128))]
    fn checked_graph(
        &self,
        py: Python<'_>,
        entry: String,
        max_depth: usize,
    ) -> PyResult<NativeResolvedGraph> {
        guarded(|| {
            let inner = py
                .detach(|| self.inner.checked_graph(&entry, max_depth))
                .map_err(|e| graph_error(py, e))?;
            Ok(NativeResolvedGraph { inner })
        })
    }

    #[pyo3(signature = (entry, max_depth=128))]
    fn analyze(&self, py: Python<'_>, entry: String, max_depth: usize) -> PyResult<Py<PyAny>> {
        guarded(|| {
            let report = py
                .detach(|| self.inner.analyze(&entry, max_depth))
                .map_err(|err| graph_error(py, err))?;
            report_object(py, report)
        })
    }

    #[pyo3(signature = (require_complete=false, max_depth=128))]
    fn check(
        &self,
        py: Python<'_>,
        require_complete: bool,
        max_depth: usize,
    ) -> PyResult<Py<PyAny>> {
        guarded(|| {
            let report = py
                .detach(|| self.inner.check(require_complete, max_depth))
                .map_err(|err| graph_error(py, err))?;
            report_object(py, report)
        })
    }

    #[pyo3(signature = (entry, max_depth=128))]
    fn resolve(
        &self,
        py: Python<'_>,
        entry: String,
        max_depth: usize,
    ) -> PyResult<NativeResolvedGraph> {
        if max_depth == 0 {
            return Err(PyValueError::new_err("max_depth must be positive"));
        }
        guarded(|| {
            let inner = py
                .detach(|| self.inner.resolve(&entry, max_depth))
                .map_err(|error| graph_error(py, error))?;
            Ok(NativeResolvedGraph { inner })
        })
    }
}

#[pyfunction]
fn import_application_documents(
    py: Python<'_>,
    files: Vec<(String, Vec<garns_syntax::snapshot::Item>)>,
) -> PyResult<NativeApplicationDocuments> {
    guarded(|| {
        let parser = source_parser()?;
        let inner = py
            .detach(|| graph::ApplicationDocuments::snapshots(parser, files))
            .map_err(|e| graph_error(py, e))?;
        Ok(NativeApplicationDocuments { inner })
    })
}

#[pyfunction]
#[pyo3(signature=(paths,cache_dir=None))]
fn load_library_documents(
    py: Python<'_>,
    paths: Vec<String>,
    cache_dir: Option<PathBuf>,
) -> PyResult<NativeApplicationDocuments> {
    guarded(|| {
        let parser = source_parser()?;
        let inner = py
            .detach(|| {
                graph::ApplicationDocuments::load_cached(parser, paths, cache_dir.as_deref())
            })
            .map_err(|error| graph_error(py, error))?;
        Ok(NativeApplicationDocuments { inner })
    })
}

#[pyfunction]
fn parse_application_documents(
    py: Python<'_>,
    files: Vec<(String, String)>,
) -> PyResult<NativeApplicationDocuments> {
    guarded(|| {
        let parser = source_parser()?;
        let inner = py
            .detach(|| graph::ApplicationDocuments::parse(parser, &files))
            .map_err(|error| graph_error(py, error))?;
        Ok(NativeApplicationDocuments { inner })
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
    module.add_class::<NativeGraphRelation>()?;
    module.add_class::<NativeGraphCallable>()?;
    module.add_class::<NativeGraphConcept>()?;
    module.add_class::<NativeGraphIdentity>()?;
    module.add_class::<NativeGraphDeclaration>()?;
    module.add_class::<NativeGraphType>()?;
    module.add_class::<NativeGraphField>()?;
    module.add_class::<NativeGraphWorld>()?;
    module.add_class::<NativeGraphResource>()?;
    module.add_class::<NativeGraphRoot>()?;
    module.add_class::<NativeResolvedGraph>()?;
    module.add_class::<NativeApplicationDocuments>()?;
    module.add_function(wrap_pyfunction!(import_application_documents, module)?)?;
    module.add_function(wrap_pyfunction!(load_library_documents, module)?)?;
    module.add_function(wrap_pyfunction!(parse_application_documents, module)?)?;
    module.add_function(wrap_pyfunction!(resolve_graph_sources, module)?)?;
    module.add_function(wrap_pyfunction!(resolve_library_sources, module)?)?;
    module.add_function(wrap_pyfunction!(resolve_application_sources, module)?)?;
    module.add_function(wrap_pyfunction!(import_graph_json, module)?)?;
    module.add_function(wrap_pyfunction!(read_graph_json, module)?)?;
    module.add("RESOLVED_GRAPH_API_VERSION", 6)?;
    Ok(())
}

fn syntax_view(py: Python<'_>, value: &graph::Syntax) -> PyResult<Py<PyAny>> {
    let data = PyDict::new(py);
    data.set_item("span", positioned(py, Some(&value.origin), value.start)?)?;
    if let Some(text) = &value.text {
        data.set_item("token", &value.kind)?;
        data.set_item("text", text)?;
    } else {
        data.set_item("node", &value.kind)?;
        let children = value
            .children
            .iter()
            .map(|child| syntax_view(py, child))
            .collect::<PyResult<Vec<_>>>()?;
        data.set_item("children", PyTuple::new(py, children)?)?;
    }
    freeze(py, data)
}
