//! What can happen to the stock of a product.

use crate::money::Cents;

/// One movement of stock. Each kind carries only the data it needs.
#[derive(Debug, PartialEq)]
pub enum Movement {
    /// The store buys `units` from a supplier at `unit_cost` each.
    Purchase { units: u32, unit_cost: Cents },
    /// A customer buys `units` at `unit_price` each.
    Sale { units: u32, unit_price: Cents },
    /// Units lost: broken, expired or stolen.
    Loss { units: u32 },
}
