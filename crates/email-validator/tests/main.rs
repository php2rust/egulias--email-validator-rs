//! The ported PHPUnit tests of egulias/email-validator, and the recorded
//! PHP answers, as one test binary.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    non_snake_case,
    reason = "test code: PHPUnit's test names, and a panic is a test failure"
)]

mod common;
mod email_lexer_test;
mod email_parser_test;
mod email_validator_test;
mod reason;
mod recorded_test;
mod result;
mod validation;
