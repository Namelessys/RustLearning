// src/traits.rs
pub mod named;

// flat re-exports so callers don't need deep paths:
pub(crate) use named::{Named, NamedMut};
