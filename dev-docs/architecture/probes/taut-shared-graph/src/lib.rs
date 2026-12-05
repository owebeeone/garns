extern crate alloc;
// Isolated probe: generated payload + derived index + immutable Python handles.
#[path = "../generated/rust/cbor.rs"]
pub mod cbor;
#[path = "../generated/rust/api.rs"]
mod payload;
mod native;
#[path = "../parity-generated/rust/api.rs"]
mod parity_payload;
mod parity;
use pyo3::prelude::*;

#[pymodule]
fn _taut_shared_graph_probe(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<native::Graph>()?;
    module.add_class::<native::Node>()?;
    module.add_class::<parity::Packet>()?;
    module.add_class::<parity::Child>()?;
    module.add_class::<parity::Values>()?;
    module.add_class::<parity::Labels>()?;
    Ok(())
}
