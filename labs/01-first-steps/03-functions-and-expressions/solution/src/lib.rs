//! Lab 1.3 · Functions and expressions.
//!
//! The receipt of a corner store. Every amount is in céntimos (1 sol = 100
//! céntimos), stored as a whole number.

/// Task 1: the total of one line of the receipt: `quantity` units of `unit_price`.
pub fn line_total(unit_price: u32, quantity: u32) -> u32 {
    unit_price * quantity
}

/// Task 2: the IGV (18 %) of `amount`, rounded to the nearest céntimo.
fn tax(amount: u32) -> u32 {
    (amount * 18 + 50) / 100
}

/// Task 2: a subtotal plus its IGV.
pub fn total_with_tax(subtotal: u32) -> u32 {
    subtotal + tax(subtotal)
}

/// Task 3: what the customer pays in cash for one line, IGV included, rounded
/// down to the 10 céntimos.
pub fn cash_total(unit_price: u32, quantity: u32) -> u32 {
    let total = total_with_tax(line_total(unit_price, quantity));
    total / 10 * 10
}
