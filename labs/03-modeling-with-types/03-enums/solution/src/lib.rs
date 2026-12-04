//! Lab 3.3 · Enums.
//!
//! A food delivery app. The size of a drink is one of three options; the
//! status of an order is one of five, and some of them carry their own data.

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
        match self {
            Size::Small => 500,
            Size::Medium => 700,
            Size::Large => 900,
        }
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
    match status {
        OrderStatus::Received => false,
        OrderStatus::Preparing { .. } => false,
        OrderStatus::OnTheWay { .. } => false,
        OrderStatus::Delivered => true,
        OrderStatus::Cancelled { .. } => true,
    }
}

/// Task 3: the message the customer sees for each status.
pub fn customer_message(status: &OrderStatus) -> String {
    match status {
        OrderStatus::Received => String::from("Recibimos tu pedido"),
        OrderStatus::Preparing { minutes_left } => {
            format!("Tu pedido estará listo en {minutes_left} minutos")
        }
        OrderStatus::OnTheWay { courier } => format!("{courier} está llevando tu pedido"),
        OrderStatus::Delivered => String::from("Tu pedido fue entregado"),
        OrderStatus::Cancelled { reason } => format!("Tu pedido fue cancelado: {reason}"),
    }
}

/// Task 4: the next status. A received order starts preparing with 15
/// minutes left; a prepared one goes out with `courier`; one on the way is
/// delivered. A delivered or cancelled order stays as it is.
pub fn advance(status: OrderStatus, courier: &str) -> OrderStatus {
    match status {
        OrderStatus::Received => OrderStatus::Preparing { minutes_left: 15 },
        OrderStatus::Preparing { .. } => OrderStatus::OnTheWay {
            courier: courier.to_string(),
        },
        OrderStatus::OnTheWay { .. } => OrderStatus::Delivered,
        OrderStatus::Delivered => OrderStatus::Delivered,
        OrderStatus::Cancelled { reason } => OrderStatus::Cancelled { reason },
    }
}
