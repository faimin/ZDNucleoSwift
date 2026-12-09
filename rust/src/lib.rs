//! Owned, thread-safe Apple bindings for nucleo.

boltffi::scaffolding!();

mod matcher;
mod search;
mod types;

pub use matcher::*;
pub use search::*;
pub use types::*;

#[cfg(test)]
mod tests;
