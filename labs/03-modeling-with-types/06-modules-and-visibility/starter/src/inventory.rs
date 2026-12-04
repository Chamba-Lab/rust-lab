//! The products of the store and their stock.

/// A product on the shelf. Its name is public; its price and stock can only
/// change through its methods.
#[derive(Debug)]
pub struct Product {
    pub name: String,
    price: u32,
    stock: u32,
}

impl Product {
    /// Task 2: a product with its price per unit and the units in stock.
    pub fn new(name: &str, price: u32, stock: u32) -> Self {
        todo!()
    }

    /// Task 2: the price of one unit.
    pub fn price(&self) -> u32 {
        todo!()
    }

    /// Task 2: the units in stock.
    pub fn stock(&self) -> u32 {
        todo!()
    }

    /// Task 3: sells `quantity` units and returns what they cost. `None`,
    /// changing nothing, if there is not enough stock or the quantity is
    /// more than the store allows in one sale.
    pub fn sell(&mut self, quantity: u32) -> Option<u32> {
        todo!()
    }
}

/// Task 4: one line of a receipt: "3 × Arroz: S/ 12.60".
pub fn receipt_line(product: &Product, quantity: u32) -> String {
    todo!()
}
