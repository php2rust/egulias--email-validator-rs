//! Port of `MultipleValidationWithAndTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/MultipleValidationWithAndTest.php

use std::iter;

use php2rs_egulias_email_validator::validation::{
    EmailValidation, EmptyValidationList, Mode, MultipleValidationWithAnd, RfcValidation,
};
use php2rs_egulias_email_validator::{EmailLexer, InvalidEmail, MultipleErrors, Warning, Warnings};

use crate::validation::mock::{Calls, MockValidation, another_dummy_reason, dummy_reason};

#[test]
fn testUsesAndLogicalOperation() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");
    let mut lexer = EmailLexer::new();
    let validation_true_calls = Calls::default();
    let validation_true = MockValidation::new(&validation_true_calls, true, Warnings::new(), None);
    let validation_false_calls = Calls::default();
    let validation_false = MockValidation::new(
        &validation_false_calls,
        false,
        Warnings::new(),
        Some(invalid_email),
    );
    let mut multiple_validation = MultipleValidationWithAnd::new(
        vec![Box::new(validation_true), Box::new(validation_false)],
        Mode::AllowAllErrors,
    )
    .unwrap();

    assert!(!multiple_validation.is_valid(b"exmpale@example.com", &mut lexer));
}

#[test]
fn testEmptyListIsNotAllowed() {
    let error = MultipleValidationWithAnd::new(Vec::new(), Mode::AllowAllErrors).unwrap_err();
    assert_eq!(EmptyValidationList, error);
    assert_eq!("Empty validation list is not allowed", error.to_string());
}

#[test]
fn testValidationIsValid() {
    let mut lexer = EmailLexer::new();
    let validation_calls = Calls::default();
    let validation = MockValidation::new(&validation_calls, true, Warnings::new(), None);
    let calls = &validation_calls;

    let mut multiple_validation =
        MultipleValidationWithAnd::new(vec![Box::new(validation)], Mode::AllowAllErrors).unwrap();

    assert!(multiple_validation.is_valid(b"example@example.com", &mut lexer));
    assert_eq!(None, multiple_validation.get_error());
    assert_eq!(1, calls.get_warnings());
}

#[test]
fn testAccumulatesWarnings() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");
    let warnings1: Warnings = iter::once((12, Warning::AddressLiteral)).collect();
    let warnings2: Warnings = iter::once((70, Warning::DomainLiteral)).collect();
    // array_merge() of two arrays with integer keys renumbers them
    let expected_result: Warnings = [(0, Warning::AddressLiteral), (1, Warning::DomainLiteral)]
        .into_iter()
        .collect();

    let mut lexer = EmailLexer::new();
    let validation1_calls = Calls::default();
    let validation1 = MockValidation::new(
        &validation1_calls,
        true,
        warnings1,
        Some(invalid_email.clone()),
    );
    let calls1 = &validation1_calls;
    let validation2_calls = Calls::default();
    let validation2 =
        MockValidation::new(&validation2_calls, false, warnings2, Some(invalid_email));
    let calls2 = &validation2_calls;

    let mut multiple_validation = MultipleValidationWithAnd::new(
        vec![Box::new(validation1), Box::new(validation2)],
        Mode::AllowAllErrors,
    )
    .unwrap();
    multiple_validation.is_valid(b"example@example.com", &mut lexer);

    assert_eq!(expected_result, multiple_validation.get_warnings());
    assert_eq!(1, calls1.get_warnings());
    assert_eq!(1, calls2.get_warnings());
}

#[test]
fn testGathersAllTheErrors() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");
    let invalid_email2 = InvalidEmail::new(another_dummy_reason(), "");

    let mut expected_result = MultipleErrors::new();
    expected_result.add_reason(dummy_reason());
    expected_result.add_reason(another_dummy_reason());

    let mut lexer = EmailLexer::new();
    let validation1_calls = Calls::default();
    let validation1 = MockValidation::new(
        &validation1_calls,
        false,
        Warnings::new(),
        Some(invalid_email),
    );
    let calls1 = &validation1_calls;
    let validation2_calls = Calls::default();
    let validation2 = MockValidation::new(
        &validation2_calls,
        false,
        Warnings::new(),
        Some(invalid_email2),
    );
    let calls2 = &validation2_calls;

    let mut multiple_validation = MultipleValidationWithAnd::new(
        vec![Box::new(validation1), Box::new(validation2)],
        Mode::AllowAllErrors,
    )
    .unwrap();
    multiple_validation.is_valid(b"example@example.com", &mut lexer);

    assert_eq!(
        Some(InvalidEmail::MultipleErrors(expected_result)),
        multiple_validation.get_error()
    );
    for calls in [calls1, calls2] {
        assert_eq!(1, calls.is_valid());
        assert_eq!(1, calls.get_warnings());
        assert_eq!(2, calls.get_error());
    }
}

#[test]
fn testStopsAfterFirstError() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");

    let mut expected_result = MultipleErrors::new();
    expected_result.add_reason(dummy_reason());

    let mut lexer = EmailLexer::new();
    let validation1_calls = Calls::default();
    let validation1 = MockValidation::new(
        &validation1_calls,
        false,
        Warnings::new(),
        Some(invalid_email),
    );
    let calls1 = &validation1_calls;
    let validation2_calls = Calls::default();
    let validation2 = MockValidation::new(&validation2_calls, false, Warnings::new(), None);
    let calls2 = &validation2_calls;

    let mut multiple_validation = MultipleValidationWithAnd::new(
        vec![Box::new(validation1), Box::new(validation2)],
        Mode::StopOnError,
    )
    .unwrap();
    multiple_validation.is_valid(b"example@example.com", &mut lexer);

    assert_eq!(
        Some(InvalidEmail::MultipleErrors(expected_result)),
        multiple_validation.get_error()
    );
    assert_eq!(1, calls1.get_warnings());
    assert_eq!(2, calls1.get_error());
    assert_eq!(0, calls2.get_warnings());
}

#[test]
fn testBreakOutOfLoopWhenError() {
    let invalid_email = InvalidEmail::new(dummy_reason(), "");

    let mut expected_result = MultipleErrors::new();
    expected_result.add_reason(dummy_reason());

    let mut lexer = EmailLexer::new();
    let validation1_calls = Calls::default();
    let validation1 = MockValidation::new(
        &validation1_calls,
        false,
        Warnings::new(),
        Some(invalid_email),
    );
    let calls1 = &validation1_calls;
    let validation2_calls = Calls::default();
    let validation2 = MockValidation::new(&validation2_calls, false, Warnings::new(), None);
    let calls2 = &validation2_calls;

    let mut multiple_validation = MultipleValidationWithAnd::new(
        vec![Box::new(validation1), Box::new(validation2)],
        Mode::StopOnError,
    )
    .unwrap();
    multiple_validation.is_valid(b"example@example.com", &mut lexer);

    assert_eq!(
        Some(InvalidEmail::MultipleErrors(expected_result)),
        multiple_validation.get_error()
    );
    assert_eq!(1, calls1.get_warnings());
    assert_eq!(2, calls1.get_error());
    assert_eq!(0, calls2.is_valid());
    assert_eq!(0, calls2.get_warnings());
    assert_eq!(0, calls2.get_error());
}

#[test]
fn testBreakoutOnInvalidEmail() {
    let mut lexer = EmailLexer::new();
    let validation_not_called_calls = Calls::default();
    let validation_not_called =
        MockValidation::new(&validation_not_called_calls, false, Warnings::new(), None);
    let calls = &validation_not_called_calls;

    let mut multiple_validation = MultipleValidationWithAnd::new(
        vec![
            Box::new(RfcValidation::new()),
            Box::new(validation_not_called),
        ],
        Mode::StopOnError,
    )
    .unwrap();

    assert!(!multiple_validation.is_valid(b"invalid-email", &mut lexer));
    assert_eq!(0, calls.is_valid());
    assert_eq!(0, calls.get_warnings());
    assert_eq!(0, calls.get_error());
}
