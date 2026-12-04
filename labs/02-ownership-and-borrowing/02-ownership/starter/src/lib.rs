//! Lab 2.2 · Ownership.
//!
//! The orders of a coffee shop. An order is a `String`: its text lives on the
//! heap, and every function here receives it by value, so it owns it.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: the order with one more item at the end, separated by ", ".
/// An empty order becomes just the item.
pub fn add_item(order: String, item: String) -> String {
    todo!()
}

/// Task 2: two identical tickets of the order: one for the kitchen, one for the customer.
pub fn two_tickets(order: String) -> (String, String) {
    todo!()
}

/// Task 3: the order and how many bytes its text has.
pub fn order_with_length(order: String) -> (String, usize) {
    todo!()
}

/// Task 4: the order marked as paid: " (pagado)" is added at the end.
pub fn mark_paid(order: String) -> String {
    todo!()
}
