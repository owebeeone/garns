use crate::{cbor, payload};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

struct Store {
    payload: payload::Graph,
    index: HashMap<String, usize>,
}
impl Store {
    fn seal(payload: payload::Graph) -> PyResult<Arc<Self>> {
        if payload.version != 1 {
            return Err(PyValueError::new_err("unsupported graph version"));
        }
        let mut index = HashMap::new();
        for (i, node) in payload.nodes.iter().enumerate() {
            if index.insert(node.id.clone(), i).is_some() {
                return Err(PyValueError::new_err("duplicate node ID"));
            }
        }
        for id in payload.roots.iter().chain(payload.nodes.iter().flat_map(|n| n.children.iter().chain(n.target.iter()))) {
            if !index.contains_key(id) {
                return Err(PyValueError::new_err("dangling reference"));
            }
        }
        Ok(Arc::new(Self { payload, index }))
    }
}
#[pyclass(frozen)]
pub struct Graph { store: Arc<Store> }
#[pymethods]
impl Graph {
    #[staticmethod]
    fn build() -> PyResult<Self> {
        let node = |id: &str, kind: &str, target: Option<&str>, boolean, integer, children: Vec<&str>| payload::Node {
            id: id.into(), kind: kind.into(), name: id.into(), target: target.map(str::to_owned),
            boolean, integer, children: children.into_iter().map(str::to_owned).collect(),
        };
        let nodes = vec![
            node("root", "module", None, None, None, vec!["left", "right", "false", "zero", "big"]),
            node("type", "type", None, None, None, vec![]),
            node("left", "alias", Some("type"), None, None, vec![]),
            node("right", "alias", Some("type"), None, None, vec![]),
            node("false", "value", None, Some(false), None, vec![]),
            node("zero", "value", None, None, Some("0".into()), vec![]),
            node("big", "value", None, None, Some("1234567890123456789012345678901234567890".into()), vec![]),
        ];
        Ok(Self { store: Store::seal(payload::Graph { version: 1, roots: vec!["root".into()], nodes })? })
    }
    #[staticmethod]
    fn from_cbor(bytes: &[u8]) -> PyResult<Self> {
        let payload = payload::Graph::decode(bytes).map_err(|e| PyValueError::new_err(format!("{e:?}")))?;
        Ok(Self { store: Store::seal(payload)? })
    }
    fn to_cbor(&self) -> Vec<u8> { cbor::encode(&self.store.payload.to_cbor()) }
    fn node(&self, id: &str) -> PyResult<Node> {
        let index = *self.store.index.get(id).ok_or_else(|| PyValueError::new_err("unknown node"))?;
        Ok(Node { store: self.store.clone(), index })
    }
    fn roots(&self) -> Vec<Node> {
        self.store.payload.roots.iter().map(|id| Node { store: self.store.clone(), index: self.store.index[id] }).collect()
    }
    fn nodes(&self) -> Vec<Node> {
        (0..self.store.payload.nodes.len()).map(|index| Node { store: self.store.clone(), index }).collect()
    }
    fn payload_address(&self) -> usize { Arc::as_ptr(&self.store) as usize }
}
#[pyclass(frozen)]
pub struct Node { store: Arc<Store>, index: usize }
#[pymethods]
impl Node {
    #[getter]
    fn id(&self) -> &str { &self.store.payload.nodes[self.index].id }
    #[getter]
    fn kind(&self) -> &str { &self.store.payload.nodes[self.index].kind }
    #[getter]
    fn name(&self) -> &str { &self.store.payload.nodes[self.index].name }
    #[getter]
    fn boolean(&self) -> Option<bool> { self.store.payload.nodes[self.index].boolean }
    #[getter]
    fn integer(&self) -> Option<&str> { self.store.payload.nodes[self.index].integer.as_deref() }
    fn target(&self) -> Option<Self> {
        self.store.payload.nodes[self.index].target.as_ref().map(|id| Self { store: self.store.clone(), index: self.store.index[id] })
    }
    fn children(&self) -> Vec<Self> {
        self.store.payload.nodes[self.index].children.iter().map(|id| Self { store: self.store.clone(), index: self.store.index[id] }).collect()
    }
    fn payload_address(&self) -> usize { Arc::as_ptr(&self.store) as usize }
    fn node_address(&self) -> usize { &self.store.payload.nodes[self.index] as *const payload::Node as usize }
}
