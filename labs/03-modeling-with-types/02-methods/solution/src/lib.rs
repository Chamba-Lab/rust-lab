//! Lab 3.2 · Methods.
//!
//! A parking lot. Its fields are private: code outside this file uses the lot
//! only through its methods. Money is in céntimos.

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
        Self {
            capacity,
            occupied: 0,
            earnings: 0,
        }
    }

    /// Task 1: how many spaces are free.
    pub fn free_spaces(&self) -> u32 {
        self.capacity - self.occupied
    }

    /// Task 2: a car comes in. Returns `true` if it found a space, and
    /// `false`, changing nothing, if the lot is full.
    pub fn park(&mut self) -> bool {
        if self.free_spaces() == 0 {
            return false;
        }
        self.occupied += 1;
        true
    }

    /// Task 3: a car leaves after `minutes`. Returns the fee it paid, which
    /// is added to the earnings. With no car in the lot, nothing changes and
    /// the fee is 0.
    pub fn leave(&mut self, minutes: u32) -> u32 {
        if self.occupied == 0 {
            return 0;
        }
        let fee = Self::fee(minutes);
        self.occupied -= 1;
        self.earnings += fee;
        fee
    }

    /// Task 3: the fee for a stay of `minutes`: every started hour is paid.
    fn fee(minutes: u32) -> u32 {
        minutes.div_ceil(60) * PRICE_PER_HOUR
    }

    /// Task 4: closes the lot for the day and returns the earnings. The lot
    /// is used up: after closing, it cannot be used again.
    pub fn close(self) -> u32 {
        self.earnings
    }
}
