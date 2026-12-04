//! Lab 3.4 · Match and patterns.
//!
//! The help desk of a software company. Every ticket is one of four kinds,
//! and the desk decides how urgent it is and how fast to answer.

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
    matches!(
        ticket,
        Ticket::Outage { .. } | Ticket::Bug { severity: 5, .. }
    )
}

/// Task 2: the priority of a ticket.
pub fn priority(ticket: &Ticket) -> Priority {
    match ticket {
        Ticket::Outage { minutes } if *minutes >= 60 => Priority::Critical,
        Ticket::Outage { .. } => Priority::High,
        Ticket::Bug {
            severity: 4..=5,
            reproducible: true,
        } => Priority::High,
        Ticket::Bug {
            severity: 4..=5, ..
        } => Priority::Medium,
        Ticket::Bug { .. } | Ticket::Question { .. } | Ticket::Spam => Priority::Low,
    }
}

/// Task 3: how many hours the desk has to give a first answer, by priority
/// and by whether the customer pays for the premium plan.
pub fn response_hours(priority: &Priority, premium: bool) -> u32 {
    match (priority, premium) {
        (Priority::Critical, _) => 1,
        (Priority::High, true) => 4,
        (Priority::High, false) => 8,
        (Priority::Medium, true) => 24,
        (Priority::Medium, false) | (Priority::Low, _) => 72,
    }
}

/// Task 4: the minutes of all the outages in a list of tickets.
pub fn outage_minutes(tickets: &[Ticket]) -> u32 {
    let mut total = 0;
    for ticket in tickets {
        if let Ticket::Outage { minutes } = ticket {
            total += minutes;
        }
    }
    total
}
