//! Exact compile-time values and evaluation over the canonical native CST.
pub mod error;
mod evaluate;
mod nfc;
mod nfc_tables;
mod syntax;
pub mod value;
pub mod validity;

pub use error::{Dependence, ErrorCode, EvalError, Origin};
pub use evaluate::{Evaluator, Host};
pub use value::{Constant, ConstantType, Scalar, Text};
