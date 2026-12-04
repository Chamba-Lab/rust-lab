//! Lab 3.2 · Methods.
//!
//! A parking lot. Its fields are private: code outside this file uses the lot
//! only through its methods. Money is in céntimos.

// While the bodies are still `todo!()`, the parameters, the fields, the
// constant and `fee` are unused, and the compiler warns about each one. This
// line silences those warnings; delete it when you finish.
#![allow(unused_variables, dead_code)]

/// The price of every started hour, in céntimos.
const PRICE_PER_HOUR: u32 = 300;

/// A parking lot during one day.
pub struct ParkingLot {
    capacity: u32,
    occupied: u32,
    earnings: u32,
}

impl ParkingLot {
    /// Task 1: an empty lot with `capacity` spaces.
    pub fn new(capacity: u32) -> Self {
        todo!()
    }

    /// Task 1: how many spaces are free.
    pub fn free_spaces(&self) -> u32 {
        todo!()
    }

    /// Task 2: a car comes in. Returns `true` if it found a space, and
    /// `false`, changing nothing, if the lot is full.
    pub fn park(&mut self) -> bool {
        todo!()
    }

    /// Task 3: a car leaves after `minutes`. Returns the fee it paid, which
    /// is added to the earnings. With no car in the lot, nothing changes and
    /// the fee is 0.
    pub fn leave(&mut self, minutes: u32) -> u32 {
        todo!()
    }

    /// Task 3: the fee for a stay of `minutes`: every started hour is paid.
    fn fee(minutes: u32) -> u32 {
        todo!()
    }

    /// Task 4: closes the lot for the day and returns the earnings. The lot
    /// is used up: after closing, it cannot be used again.
    pub fn close(self) -> u32 {
        todo!()
    }
}
