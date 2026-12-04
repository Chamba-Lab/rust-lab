//! Lab 3.6 · Modules and visibility.
//!
//! The library of a small grocery store, split into modules: `money` formats
//! amounts, `inventory` keeps the products, and `rules`, private, holds the
//! store's rules. Money is in céntimos.

// While the bodies are still `todo!()`, the parameters, the fields and the
// rules are unused, and the compiler warns about each one. This line silences
// those warnings in every module; delete it when you finish.
#![allow(unused_variables, dead_code)]

pub mod inventory;
pub mod money;
mod rules;

// Users of the library write `store::Product` instead of
// `store::inventory::Product`.
pub use inventory::Product;
