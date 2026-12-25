//! Port of `RFCValidationTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/RFCValidationTest.php

use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::validation::{EmailValidation, RfcValidation};

use crate::common::{bytes, encode_error, encode_warnings, provider};

/// `setUp()`: a new validation and lexer for each test.
fn set_up() -> (RfcValidation, EmailLexer) {
    (RfcValidation::new(), EmailLexer::new())
}

#[test]
fn testValidEmails() {
    for row in provider("Validation/RFCValidationTest::getValidEmails") {
        let email = bytes(&row[0]);
        let (mut validator, mut lexer) = set_up();
        assert!(validator.is_valid(&email, &mut lexer), "{email:?}");
    }
}

#[test]
fn testValidEmailsWithWarningsCheck() {
    for row in provider("Validation/RFCValidationTest::getValidEmailsWithWarnings") {
        let (email, expected_warnings) = (bytes(&row[0]), &row[1]);
        let (mut validator, mut lexer) = set_up();
        assert!(validator.is_valid(&email, &mut lexer), "{email:?}");
        assert_eq!(
            *expected_warnings,
            encode_warnings(&validator.get_warnings()),
            "{email:?}"
        );
    }
}

#[test]
fn testInvalidUTF8Email() {
    let (mut validator, mut lexer) = set_up();
    let email = b"\x80\x81\x82@\x83\x84\x85.\x86\x87\x88";
    assert!(!validator.is_valid(email, &mut lexer));
}

#[test]
fn testInvalidEmails() {
    for row in provider("Validation/RFCValidationTest::getInvalidEmails") {
        let email = bytes(&row[0]);
        let (mut validator, mut lexer) = set_up();
        assert!(!validator.is_valid(&email, &mut lexer), "{email:?}");
    }
}

#[test]
fn testInvalidDEmailsWithErrorsCheck() {
    for row in provider("Validation/RFCValidationTest::getInvalidEmailsWithErrors") {
        let (error, email) = (&row[0], bytes(&row[1]));
        let (mut validator, mut lexer) = set_up();
        assert!(!validator.is_valid(&email, &mut lexer), "{email:?}");
        assert_eq!(
            *error,
            encode_error(validator.get_error().as_ref()),
            "{email:?}"
        );
    }
}
