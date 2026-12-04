//! Lab 3.6 · Modules and visibility.
//!
//! The library of a small grocery store, split into modules: `money` formats
//! amounts, `inventory` keeps the products, and `rules`, private, holds the
//! store's rules. Money is in céntimos.

pub mod inventory;
pub mod money;
mod rules;

// Users of the library write `store::Product` instead of
// `store::inventory::Product`.
pub use inventory::Product;
