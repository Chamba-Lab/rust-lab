//! The rules of the store. The module is private: only code in this crate
//! can use what it shares with `pub(crate)`.

/// No sale can take more than this many units of one product.
pub(crate) const MAX_PER_SALE: u32 = 10;
