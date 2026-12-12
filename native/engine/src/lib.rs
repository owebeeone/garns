//! Typed query catalogue for the GARNS resolver.
#![forbid(unsafe_code)]

mod binding;
pub mod catalogue;
mod compatible;
pub mod db;
mod driver;
mod expansion;
mod projection;
mod reference;
mod requirements;
mod scalar;
mod selection;
