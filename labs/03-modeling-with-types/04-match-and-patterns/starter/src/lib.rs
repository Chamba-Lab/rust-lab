//! Lab 3.4 · Match and patterns.
//!
//! The help desk of a software company. Every ticket is one of four kinds,
//! and the desk decides how urgent it is and how fast to answer.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// What a ticket is about.
#[derive(Debug, PartialEq)]
pub enum Ticket {
    /// A customer asks how to do something.
    Question { topic: String },
    /// Something does not work. Severity goes from 1 (cosmetic) to 5 (data loss).
    Bug { severity: u8, reproducible: bool },
    /// The service is down for everybody, for `minutes` so far.
    Outage { minutes: u32 },
    /// Not a real ticket.
    Spam,
}

/// How soon a ticket must be handled.
#[derive(Debug, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

/// Task 1: whether a ticket wakes someone up at night: any outage, or a bug
/// of severity 5.
pub fn is_urgent(ticket: &Ticket) -> bool {
    todo!()
}

/// Task 2: the priority of a ticket.
pub fn priority(ticket: &Ticket) -> Priority {
    todo!()
}

/// Task 3: how many hours the desk has to give a first answer, by priority
/// and by whether the customer pays for the premium plan.
pub fn response_hours(priority: &Priority, premium: bool) -> u32 {
    todo!()
}

/// Task 4: the minutes of all the outages in a list of tickets.
pub fn outage_minutes(tickets: &[Ticket]) -> u32 {
    todo!()
}
