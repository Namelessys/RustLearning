pub mod named;

// flat re-exports so callers don't need deep paths:
pub use named::{Named, NamedMut, Greeter};