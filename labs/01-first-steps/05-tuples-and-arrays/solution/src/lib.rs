//! Lab 1.5 · Tuples and arrays.
//!
//! The weekly sales of a juice stand, in céntimos. A week is an array of 7
//! days: index 0 is Monday and index 6 is Sunday.

/// Task 1: an amount in céntimos split into whole soles and the céntimos left.
pub fn split_soles(cents: u32) -> (u32, u32) {
    (cents / 100, cents % 100)
}

/// Task 2: the total sales of the week.
pub fn weekly_total(sales: [u32; 7]) -> u32 {
    let mut total = 0;
    for amount in sales {
        total += amount;
    }
    total
}

/// Task 3: the sales of one day, numbered as people say it: 1 is Monday and 7 is Sunday.
pub fn sales_on_day(sales: [u32; 7], day: usize) -> u32 {
    sales[day - 1]
}

/// Task 4: the best day of the week, as `(day number, sales)`, with days numbered
/// from 1. When two days tie, the earlier one wins.
pub fn best_day(sales: [u32; 7]) -> (usize, u32) {
    let (mut best_index, mut best_amount) = (0, sales[0]);
    for i in 1..sales.len() {
        if sales[i] > best_amount {
            best_index = i;
            best_amount = sales[i];
        }
    }
    (best_index + 1, best_amount)
}
