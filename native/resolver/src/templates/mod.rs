//! Production template machinery (Rust resolver plan, Phase 3).
//!
//! Arguments are formed once, before binding or candidate matching. The algorithms
//! here operate on their interned identities; they never reinterpret source syntax.
//! `model` owns terms, environments and instance identities, `binding` owns positional
//! binding and expansion, and `matching` owns deduction and partial ordering.

mod binding;
mod admission;
mod binder;
mod source_binding;
mod parity;
mod constants;
mod conditions;
mod condition_proofs;
mod indexing;
mod reference_uses;
mod value_uses;
mod argument_uses;
mod constructor_uses;
mod expansion_uses;
mod index_uses;
mod failed_uses;
mod family_uses;
mod guard_uses;
mod guard_proofs;
mod recipe_sets;
mod rules;
mod guard_projection;
mod guard_pack_projection;
mod capture_uses;
mod execution;
mod retained_candidate;
mod retained_eligibility;
mod retained_expression_plan;
mod retained_values;
mod retained_value_frames;
mod retained_value_eval;
mod retained_value_operator;
mod retained_projection;
mod retained_requirements;
mod retained_selection;
mod retained_support;
mod retained_support_composition;
mod retained_support_records;
mod type_uses;
mod pack_index_uses;
mod pack_builtin_uses;
mod matching;
mod model;
mod semantic;
mod resolve;
mod specializations;
pub mod uses;

pub use binding::{ArgumentList, Binding, Expansion, Formal, PackIndex, Segment, Signature, Slot};
pub use matching::{Candidate, Captures, Deduction, PatternKey, Registry, Selection};
pub use model::*;
pub use resolve::{RouteAudit, Session};
pub use parity::replay_plain;
