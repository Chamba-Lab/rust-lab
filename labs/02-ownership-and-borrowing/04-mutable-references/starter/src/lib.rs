//! Lab 2.4 · Mutable references.
//!
//! The cash box of a market stall. Amounts are in céntimos. Every function
//! receives a mutable borrow and changes the caller's value in place.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: adds the amount of one sale to the day's total.
pub fn add_sale(total: &mut u32, amount: u32) {
    todo!()
}

/// Task 2: adds a note at the end of the day's log, separated by "; ".
/// An empty log becomes just the note.
pub fn add_note(log: &mut String, note: &String) {
    todo!()
}

/// Task 3: lowers every price by `percent` percent, rounding down to the céntimo.
pub fn apply_discount(prices: &mut [u32; 4], percent: u32) {
    todo!()
}

/// Task 4: moves `amount` from one box to the other. When `from` has less,
/// it moves everything `from` has.
pub fn transfer(from: &mut u32, to: &mut u32, amount: u32) {
    todo!()
}
