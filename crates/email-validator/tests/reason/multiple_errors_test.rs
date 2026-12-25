//! Port of `MultipleErrorsTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Reason/MultipleErrorsTest.php

use php2rs_egulias_email_validator::{MultipleErrors, Reason};

use crate::validation::mock::{another_dummy_reason, dummy_reason};

#[test]
fn testRegisterSameReason() {
    let error1 = dummy_reason();
    let error2 = dummy_reason();

    let mut multi_error = MultipleErrors::new();
    multi_error.add_reason(error1);
    multi_error.add_reason(error2);

    assert_eq!(1, multi_error.get_reasons().len());
}

#[test]
fn testRegisterDifferentReasons() {
    let error1 = dummy_reason();
    let error2 = another_dummy_reason();
    let mut expected_reason = error1.description().as_bytes().to_vec();
    expected_reason.push(b'\n');
    expected_reason.extend_from_slice(error2.description().as_bytes());
    expected_reason.push(b'\n');

    let mut multi_error = MultipleErrors::new();
    multi_error.add_reason(error1.clone());
    multi_error.add_reason(error2);

    assert_eq!(2, multi_error.get_reasons().len());
    assert_eq!(expected_reason, multi_error.description().as_bytes());
    assert_eq!(error1, multi_error.reason());
}

#[test]
fn testRetrieveFirstReasonWithReasonCodeEqualsZero() {
    let error1 = dummy_reason();

    let mut multi_error = MultipleErrors::new();
    multi_error.add_reason(error1.clone());

    assert_eq!(error1, multi_error.reason());
}

#[test]
fn testRetrieveFirstReasonWithReasonCodeDistinctToZero() {
    let error1 = another_dummy_reason();

    let mut multi_error = MultipleErrors::new();
    multi_error.add_reason(error1.clone());

    assert_eq!(error1, multi_error.reason());
}

#[test]
fn testRetrieveFirstReasonWithNoReasonAdded() {
    let multi_error = MultipleErrors::new();

    assert_eq!(Reason::Empty, multi_error.reason());
}
