//! Port of `ResultTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Result/ResultTest.php

use php2rs_egulias_email_validator::{EmailResult, Reason};

#[test]
fn testResultIsValidEmail() {
    let result = EmailResult::Valid;
    let expected_code = 0;
    let expected_description = "Valid email";

    assert!(result.is_valid());
    assert_eq!(expected_code, result.code());
    assert_eq!(
        expected_description.as_bytes(),
        result.description().as_bytes()
    );
}

#[test]
fn testResultIsInvalidEmail() {
    let reason = Reason::CharNotAllowed;
    let token = "T";
    let result = EmailResult::invalid(reason.clone(), token);
    let expected_code = reason.code();
    let mut expected_description = reason.description().as_bytes().to_vec();
    expected_description.extend_from_slice(b" in char ");
    expected_description.extend_from_slice(token.as_bytes());

    assert!(!result.is_valid());
    assert_eq!(expected_code, result.code());
    assert_eq!(expected_description, result.description().as_bytes());
}
