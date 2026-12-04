//! Money, kept apart from units.

/// An amount of money in céntimos. A newtype: a `u32` of units cannot be
/// passed where `Cents` is expected, or the other way around.
#[derive(Debug, PartialEq)]
pub struct Cents(pub u32);
