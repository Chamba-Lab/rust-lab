//! Lab 3.3 · Enums.
//!
//! A food delivery app. The size of a drink is one of three options; the
//! status of an order is one of five, and some of them carry their own data.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// The size of a drink.
#[derive(Debug, PartialEq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

impl Size {
    /// Task 1: the price of a drink of this size, in céntimos.
    pub fn price(&self) -> u32 {
        todo!()
    }
}

/// Where an order is. Each status carries only the data that makes sense in it.
#[derive(Debug, PartialEq)]
pub enum OrderStatus {
    Received,
    Preparing { minutes_left: u32 },
    OnTheWay { courier: String },
    Delivered,
    Cancelled { reason: String },
}

/// Task 2: whether the order is over: delivered or cancelled.
pub fn is_finished(status: &OrderStatus) -> bool {
    todo!()
}

/// Task 3: the message the customer sees for each status.
pub fn customer_message(status: &OrderStatus) -> String {
    todo!()
}

/// Task 4: the next status. A received order starts preparing with 15
/// minutes left; a prepared one goes out with `courier`; one on the way is
/// delivered. A delivered or cancelled order stays as it is.
pub fn advance(status: OrderStatus, courier: &str) -> OrderStatus {
    todo!()
}
