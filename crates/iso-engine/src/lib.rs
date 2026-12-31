#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

pub use iso_engine_core::*;
pub use macroquad;

#[doc = include_str!("prelude/mod.md")]
pub mod prelude;
