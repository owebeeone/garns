//! Production template machinery (Rust resolver plan, Phase 3).
//!
//! Arguments are formed once, before binding or candidate matching. The algorithms
//! here operate on their interned identities; they never reinterpret source syntax.
//! `model` owns terms, environments and instance identities, `binding` owns positional
//! binding and expansion, and `matching` owns deduction and partial ordering.

mod admission;
mod binder;
mod binding;
pub mod capture;
mod capture_uses;
mod conditions;
mod constants;
mod constructor_uses;
mod execution;
mod expansion_uses;
mod failed_uses;
mod family_uses;
mod guard_pack_projection;
mod guard_projection;
mod guard_proofs;
mod index_uses;
mod indexing;
mod matching;
mod model;
mod pack_builtin_uses;
mod parity;
mod recipe_sets;
mod reference_uses;
mod resolve;
mod retained_candidate;
mod retained_eligibility;
mod retained_expression_plan;
mod retained_projection;
mod retained_requirements;
mod retained_selection;
mod retained_support;
mod retained_support_composition;
mod retained_support_records;
mod retained_value_eval;
mod retained_value_frames;
mod retained_value_operator;
mod retained_values;
mod rules;
mod semantic;
mod source_binding;
mod specializations;
pub mod uses;
mod value_uses;
mod zip_failures;

pub use binding::{ArgumentList, Binding, Expansion, Formal, PackIndex, Segment, Signature, Slot};
pub use matching::{Candidate, Captures, Deduction, PatternKey, Registry, Selection};
pub use model::*;
pub use parity::replay_plain;
pub use resolve::{RouteAudit, Session};
