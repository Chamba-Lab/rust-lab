//! Lab 1.2 · Variables and types.
//!
//! Each function is one task of the README. The signatures are given: lab 1.3
//! teaches how to write functions. You only write the body.

/// Task 1: the average of three whole-number grades, with its decimals.
pub fn average(a: i32, b: i32, c: i32) -> f64 {
    let sum = a + b + c;
    let sum = sum as f64;
    sum / 3.0
}

/// Task 2: the weight of a shipment of `boxes` boxes of `grams_per_box` grams each.
pub fn total_weight_grams(boxes: u8, grams_per_box: u8) -> u32 {
    let boxes = boxes as u32;
    let grams_per_box = grams_per_box as u32;
    boxes * grams_per_box
}

/// Task 3: a deposit after three years earning `yearly_rate` (0.10 is 10 %) each year.
pub fn balance_after_three_years(deposit: f64, yearly_rate: f64) -> f64 {
    let mut balance = deposit;
    balance = balance * (1.0 + yearly_rate);
    balance = balance * (1.0 + yearly_rate);
    balance = balance * (1.0 + yearly_rate);
    balance
}

/// Task 4: an amount in soles, rounded to the nearest whole sol.
pub fn to_whole_soles(amount: f64) -> i64 {
    amount.round() as i64
}
