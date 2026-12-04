//! Project 3.P · The stock of a store.
//!
//! One product's stock and the movements that change it. The types make
//! invalid states impossible to build: units and money never mix, the stock
//! never goes below zero, and a movement that cannot happen changes nothing.

mod money;
mod movement;
mod stock;

pub use money::Cents;
pub use movement::Movement;
pub use stock::{Stock, StockStatus, apply_all};
