//! Runs the acceptance tests of ../acceptance against this reference.
//! The file is shared, not copied: both always test the same contract.

#[path = "../../acceptance/tests/acceptance.rs"]
mod acceptance;
