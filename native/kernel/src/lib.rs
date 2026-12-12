//! Session-local resolution primitives for GARNS.
#![forbid(unsafe_code)]

pub mod dependence;
pub mod faults;
pub mod packs;
pub use dependence::{Facet, InputPath, Path, Work};
pub use faults::{Failure, FaultKind, Result};
pub use garns_decl::{declarations, intern};
mod layers;
mod semantic;
mod signature;
mod store;
mod terms;
pub use signature::{ArgumentList, Binding, Formal, Segment, Signature, Slot};
pub use store::{Store, StoreMetrics};
pub use terms::*;
pub mod execution;
pub mod matching;
pub use matching::{
    Candidate, Captures, Deduction, MatchInput, MatchReason, MatchRecord, PatternKey, Registry,
    Selection,
};

mod binder;
mod binding;
pub use binder::*;
