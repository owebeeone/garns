//! GARNS resolver with variadic templates (dev-docs/RustResolver-ImplementationPlan-DRAFT.md).
//!
//! Pure Rust; the Python bindings live in `native/parser`. Phase 1 holds the Gate 0
//! prototype (`prototype`): one program shape end to end, built on the plan's data model
//! (interned identities, shared pack slices, per-instance memoization, depth counting).

pub use garns_decl::{cst, declarations, intern, stack};
pub mod packs;
pub mod prototype;
pub mod templates;
pub mod resolved_graph;
pub(crate) mod application;
extern crate alloc;
