//! Lab 1.4 · Control flow.
//!
//! A savings account. Balances and fees in céntimos are whole numbers (`u32`);
//! interest calculations use `f64`, as in lab 1.2.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: the monthly maintenance fee, in céntimos, for a balance in céntimos.
/// Under 1000 soles it is 10 soles; under 5000 soles, 5 soles; from 5000 on, free.
pub fn monthly_fee(balance: u32) -> u32 {
    todo!()
}

/// Task 2: a deposit after `years` years earning `yearly_rate` (0.10 is 10 %) each year.
pub fn balance_after_years(deposit: f64, yearly_rate: f64, years: u32) -> f64 {
    todo!()
}

/// Task 3: how many whole years a deposit needs, earning `yearly_rate` each year,
/// to reach `goal`. `deposit` and `yearly_rate` are greater than zero.
pub fn years_to_reach(deposit: f64, yearly_rate: f64, goal: f64) -> u32 {
    todo!()
}

/// Task 4: the smallest monthly deposit, in whole soles, that reaches `goal`
/// after `months` months. At the end of each month the balance earns
/// `monthly_rate` and then the deposit is added; the balance starts at zero.
/// `goal` and `months` are greater than zero.
pub fn monthly_deposit_needed(goal: f64, monthly_rate: f64, months: u32) -> u32 {
    todo!()
}
