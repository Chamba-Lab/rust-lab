//! Amounts of money for people to read.

/// Task 1: an amount in céntimos as soles, with two decimals: 1250 is
/// "S/ 12.50" and 5 is "S/ 0.05".
pub fn format_soles(cents: u32) -> String {
    format!("S/ {}.{:02}", cents / 100, cents % 100)
}
