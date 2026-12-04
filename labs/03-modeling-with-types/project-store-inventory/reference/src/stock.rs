//! The stock of one product and its money.

use crate::money::Cents;
use crate::movement::Movement;

/// How the shelf looks, for the person who orders more.
#[derive(Debug, PartialEq)]
pub enum StockStatus {
    /// No units left.
    OutOfStock,
    /// At or below the reorder level: time to buy more.
    Low { units: u32 },
    /// Above the reorder level.
    Available { units: u32 },
}

/// The stock of one product. The fields are private: the only way to change
/// them is `apply`, which keeps every rule.
#[derive(Debug)]
pub struct Stock {
    name: String,
    reorder_level: u32,
    units: u32,
    spent: u32,
    revenue: u32,
    last_sale_price: Option<u32>,
}

impl Stock {
    /// A product with no units, no money moved and no sales yet.
    pub fn new(name: &str, reorder_level: u32) -> Self {
        Self {
            name: name.to_string(),
            reorder_level,
            units: 0,
            spent: 0,
            revenue: 0,
            last_sale_price: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn units(&self) -> u32 {
        self.units
    }

    /// What the store paid for all its purchases.
    pub fn spent(&self) -> Cents {
        Cents(self.spent)
    }

    /// What customers paid for all the sales.
    pub fn revenue(&self) -> Cents {
        Cents(self.revenue)
    }

    /// Revenue minus spending, in céntimos. Negative while the store has not
    /// sold enough to pay for what it bought.
    pub fn profit(&self) -> i64 {
        self.revenue as i64 - self.spent as i64
    }

    /// The unit price of the most recent sale, if there was one.
    pub fn last_sale_price(&self) -> Option<Cents> {
        let price = self.last_sale_price?;
        Some(Cents(price))
    }

    pub fn status(&self) -> StockStatus {
        match self.units {
            0 => StockStatus::OutOfStock,
            units if units <= self.reorder_level => StockStatus::Low { units },
            units => StockStatus::Available { units },
        }
    }

    /// Applies one movement. Returns `false`, changing nothing, if it cannot
    /// happen: zero units, more units out than in stock, or numbers too large
    /// for a `u32`.
    pub fn apply(&mut self, movement: &Movement) -> bool {
        match movement {
            Movement::Purchase { units, unit_cost } => self.purchase(*units, unit_cost.0),
            Movement::Sale { units, unit_price } => self.sell(*units, unit_price.0),
            Movement::Loss { units } => self.lose(*units),
        }
    }

    fn purchase(&mut self, units: u32, unit_cost: u32) -> bool {
        let Some((new_units, new_spent)) = self.purchase_result(units, unit_cost) else {
            return false;
        };
        self.units = new_units;
        self.spent = new_spent;
        true
    }

    fn purchase_result(&self, units: u32, unit_cost: u32) -> Option<(u32, u32)> {
        if units == 0 {
            return None;
        }
        let new_units = self.units.checked_add(units)?;
        let new_spent = self.spent.checked_add(units.checked_mul(unit_cost)?)?;
        Some((new_units, new_spent))
    }

    fn sell(&mut self, units: u32, unit_price: u32) -> bool {
        let Some((new_units, new_revenue)) = self.sale_result(units, unit_price) else {
            return false;
        };
        self.units = new_units;
        self.revenue = new_revenue;
        self.last_sale_price = Some(unit_price);
        true
    }

    fn sale_result(&self, units: u32, unit_price: u32) -> Option<(u32, u32)> {
        if units == 0 {
            return None;
        }
        let new_units = self.units.checked_sub(units)?;
        let new_revenue = self.revenue.checked_add(units.checked_mul(unit_price)?)?;
        Some((new_units, new_revenue))
    }

    fn lose(&mut self, units: u32) -> bool {
        if units == 0 {
            return false;
        }
        let Some(new_units) = self.units.checked_sub(units) else {
            return false;
        };
        self.units = new_units;
        true
    }
}

/// Applies the movements in order and returns how many were rejected. A
/// rejected movement does not stop the ones after it.
pub fn apply_all(stock: &mut Stock, movements: &[Movement]) -> usize {
    let mut rejected = 0;
    for movement in movements {
        if !stock.apply(movement) {
            rejected += 1;
        }
    }
    rejected
}
