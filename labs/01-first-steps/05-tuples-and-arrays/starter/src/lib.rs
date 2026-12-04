//! Lab 1.5 · Tuples and arrays.
//!
//! The weekly sales of a juice stand, in céntimos. A week is an array of 7
//! days: index 0 is Monday and index 6 is Sunday.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: an amount in céntimos split into whole soles and the céntimos left.
pub fn split_soles(cents: u32) -> (u32, u32) {
    todo!()
}

/// Task 2: the total sales of the week.
pub fn weekly_total(sales: [u32; 7]) -> u32 {
    todo!()
}

/// Task 3: the sales of one day, numbered as people say it: 1 is Monday and 7 is Sunday.
pub fn sales_on_day(sales: [u32; 7], day: usize) -> u32 {
    todo!()
}

/// Task 4: the best day of the week, as `(day number, sales)`, with days numbered
/// from 1. When two days tie, the earlier one wins.
pub fn best_day(sales: [u32; 7]) -> (usize, u32) {
    todo!()
}
