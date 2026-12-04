//! Lab 3.1 · Structs.
//!
//! The parcel desk of a courier company. A parcel is a struct with named
//! fields; the size of a box is a tuple struct.

/// A parcel to deliver. Money is in céntimos and weight in grams.
#[derive(Debug, PartialEq)]
pub struct Parcel {
    pub destination: String,
    pub weight_grams: u32,
    pub express: bool,
}

/// The outside size of a box, in centimeters: length, width and height.
#[derive(Debug, PartialEq)]
pub struct BoxSize(pub u32, pub u32, pub u32);

/// Task 1: a new regular (not express) parcel.
pub fn new_parcel(destination: &str, weight_grams: u32) -> Parcel {
    Parcel {
        destination: destination.to_string(),
        weight_grams,
        express: false,
    }
}

/// Task 2: the price of a parcel: 800 céntimos, plus 250 for every started
/// kilogram, all doubled for express.
pub fn shipping_price(parcel: &Parcel) -> u32 {
    let kilos = parcel.weight_grams.div_ceil(1000);
    let price = 800 + 250 * kilos;
    if parcel.express { price * 2 } else { price }
}

/// Task 3: the weight the company charges for, in grams: the real weight or
/// the volumetric weight of the box (one gram for every 5 cm³), whichever is
/// larger.
pub fn billable_weight(parcel: &Parcel, size: &BoxSize) -> u32 {
    let volumetric = size.0 * size.1 * size.2 / 5;
    if volumetric > parcel.weight_grams {
        volumetric
    } else {
        parcel.weight_grams
    }
}

/// Task 4: the same parcel, sent to a new destination.
pub fn redirect(parcel: Parcel, destination: &str) -> Parcel {
    Parcel {
        destination: destination.to_string(),
        ..parcel
    }
}
