//! Session-local resolution primitives for GARNS.
#![forbid(unsafe_code)]

pub mod dependence;
pub mod faults;
pub mod packs;
pub use dependence::{Facet, InputPath, Path, Work};
pub use faults::{Failure, FaultKind, Result};
pub use garns_decl::{declarations, intern};
