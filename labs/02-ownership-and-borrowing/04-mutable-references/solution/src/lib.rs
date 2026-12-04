//! Lab 2.4 · Mutable references.
//!
//! The cash box of a market stall. Amounts are in céntimos. Every function
//! receives a mutable borrow and changes the caller's value in place.

/// Task 1: adds the amount of one sale to the day's total.
pub fn add_sale(total: &mut u32, amount: u32) {
    *total += amount;
}

/// Task 2: adds a note at the end of the day's log, separated by "; ".
/// An empty log becomes just the note.
pub fn add_note(log: &mut String, note: &String) {
    if !log.is_empty() {
        log.push_str("; ");
    }
    log.push_str(note);
}

/// Task 3: lowers every price by `percent` percent, rounding down to the céntimo.
pub fn apply_discount(prices: &mut [u32; 4], percent: u32) {
    for price in prices {
        *price = *price * (100 - percent) / 100;
    }
}

/// Task 4: moves `amount` from one box to the other. When `from` has less,
/// it moves everything `from` has.
pub fn transfer(from: &mut u32, to: &mut u32, amount: u32) {
    let moved = if *from < amount { *from } else { amount };
    *from -= moved;
    *to += moved;
}
