//! Lab 1.3 · Functions and expressions.
//!
//! The receipt of a corner store. Every amount is in céntimos (1 sol = 100
//! céntimos), stored as a whole number.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: the total of one line of the receipt: `quantity` units of `unit_price`.
pub fn line_total(unit_price: u32, quantity: u32) -> u32 {
    todo!()
}

// Task 2: write your function `tax` here.

/// Task 2: a subtotal plus its IGV.
pub fn total_with_tax(subtotal: u32) -> u32 {
    todo!()
}

/// Task 3: what the customer pays in cash for one line, IGV included, rounded
/// down to the 10 céntimos.
pub fn cash_total(unit_price: u32, quantity: u32) -> u32 {
    todo!()
}
