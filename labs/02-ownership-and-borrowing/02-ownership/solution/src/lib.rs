//! Lab 2.2 · Ownership.
//!
//! The orders of a coffee shop. An order is a `String`: its text lives on the
//! heap, and every function here receives it by value, so it owns it.

/// Task 1: the order with one more item at the end, separated by ", ".
/// An empty order becomes just the item.
pub fn add_item(order: String, item: String) -> String {
    if order.is_empty() {
        item
    } else {
        format!("{order}, {item}")
    }
}

/// Task 2: two identical tickets of the order: one for the kitchen, one for the customer.
pub fn two_tickets(order: String) -> (String, String) {
    (order.clone(), order)
}

/// Task 3: the order and how many bytes its text has.
pub fn order_with_length(order: String) -> (String, usize) {
    let length = order.len();
    (order, length)
}

/// Task 4: the order marked as paid: " (pagado)" is added at the end.
pub fn mark_paid(mut order: String) -> String {
    order.push_str(" (pagado)");
    order
}
