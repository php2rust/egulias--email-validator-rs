//! Port of `EmailValidatorTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/EmailValidatorTest.php

use php2rs_egulias_email_validator::validation::{Mode, MultipleValidationWithAnd};
use php2rs_egulias_email_validator::{EmailValidator, InvalidEmail, Warnings};

use crate::validation::mock::{Calls, MockValidation, dummy_reason};

#[test]
fn testValidationIsUsed() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");
    let mut validator = EmailValidator::new();
    let validation_calls = Calls::default();
    let mut validation = MockValidation::new(
        &validation_calls,
        true,
        Warnings::new(),
        Some(invalid_email),
    );

    assert!(validator.is_valid(b"example@example.com", &mut validation));
    assert_eq!(1, validation_calls.is_valid());
    assert_eq!(1, validation_calls.get_warnings());
    assert_eq!(1, validation_calls.get_error());
}

#[test]
fn testMultipleValidation() {
    let mut validator = EmailValidator::new();
    let validation_calls = Calls::default();
    let validation = MockValidation::new(&validation_calls, true, Warnings::new(), None);
    let calls = &validation_calls;
    let mut multiple =
        MultipleValidationWithAnd::new(vec![Box::new(validation)], Mode::AllowAllErrors).unwrap();

    assert!(validator.is_valid(b"example@example.com", &mut multiple));
    assert_eq!(1, calls.is_valid());
    assert_eq!(1, calls.get_warnings());
    assert_eq!(0, calls.get_error());
}

#[test]
fn testValidationIsFalse() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");
    let mut validator = EmailValidator::new();
    let validation_calls = Calls::default();
    let mut validation = MockValidation::new(
        &validation_calls,
        false,
        Warnings::new(),
        Some(invalid_email.clone()),
    );

    assert!(!validator.is_valid(b"example@example.com", &mut validation));
    assert!(!validator.has_warnings());
    assert_eq!(&Warnings::new(), validator.get_warnings());
    assert_eq!(Some(&invalid_email), validator.get_error());
    assert_eq!(1, validation_calls.is_valid());
    assert_eq!(1, validation_calls.get_warnings());
    assert_eq!(1, validation_calls.get_error());
}
