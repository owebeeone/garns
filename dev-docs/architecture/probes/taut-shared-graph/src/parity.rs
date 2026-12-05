//! Handwritten direct-field exposure, without graph navigation conveniences.
use crate::{cbor, parity_payload};
use pyo3::exceptions::{PyIndexError, PyKeyError, PyValueError};
use pyo3::prelude::*;
use std::sync::Arc;

#[pyclass(frozen)]
pub struct Packet { owner: Arc<parity_payload::Packet> }
#[pymethods]
impl Packet {
    #[staticmethod]
    fn from_cbor(bytes: &[u8]) -> PyResult<Self> {
        let value = parity_payload::Packet::decode(bytes).map_err(|e| PyValueError::new_err(format!("{e:?}")))?;
        Ok(Self { owner: Arc::new(value) })
    }
    #[staticmethod]
    fn rust_default() -> Self { Self { owner: Arc::new(parity_payload::Packet::default()) } }
    fn to_cbor(&self) -> Vec<u8> { cbor::encode(&self.owner.to_cbor()) }
    #[getter]
    fn child(&self) -> Child { Child { owner: self.owner.clone() } }
    #[getter]
    fn maybe(&self) -> Option<&str> { self.owner.maybe.as_deref() }
    #[getter]
    fn values(&self) -> Values { Values { owner: self.owner.clone() } }
    #[getter]
    fn labels(&self) -> Labels { Labels { owner: self.owner.clone() } }
    #[getter]
    fn choice(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(py.import("parity_api")?.getattr("Choice")?.call1((self.owner.choice.wire(),))?.unbind())
    }
    #[getter]
    fn text(&self) -> Option<&str> { self.owner.text.as_deref() }
    #[getter]
    fn count(&self) -> Option<i64> { self.owner.count }
    #[getter]
    fn boolean(&self) -> bool { self.owner.boolean }
    fn payload_address(&self) -> usize { Arc::as_ptr(&self.owner) as usize }
}
#[pyclass(frozen)]
pub struct Child { owner: Arc<parity_payload::Packet> }
#[pymethods]
impl Child {
    #[getter]
    fn label(&self) -> &str { &self.owner.child.label }
    fn payload_address(&self) -> usize { Arc::as_ptr(&self.owner) as usize }
}
#[pyclass(frozen)]
pub struct Values { owner: Arc<parity_payload::Packet> }
#[pymethods]
impl Values {
    fn __len__(&self) -> usize { self.owner.values.len() }
    fn __getitem__(&self, index: isize) -> PyResult<i64> {
        let size = self.owner.values.len() as isize;
        let index = if index < 0 { index + size } else { index };
        self.owner.values.get(index as usize).copied().ok_or_else(|| PyIndexError::new_err(index))
    }
}
#[pyclass(frozen)]
pub struct Labels { owner: Arc<parity_payload::Packet> }
#[pymethods]
impl Labels {
    fn __len__(&self) -> usize { self.owner.labels.len() }
    fn __getitem__(&self, key: &str) -> PyResult<i64> {
        self.owner.labels.get(key).copied().ok_or_else(|| PyKeyError::new_err(key.to_owned()))
    }
    fn keys(&self) -> Vec<String> { self.owner.labels.keys().cloned().collect() }
}
