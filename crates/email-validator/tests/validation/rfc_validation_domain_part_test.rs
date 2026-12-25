//! Port of `RFCValidationDomainPartTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/RFCValidationDomainPartTest.php

use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::validation::{EmailValidation, RfcValidation};

use crate::common::{bytes, encode_error, provider};

/// `setUp()`: a new validation and lexer for each test.
fn set_up() -> (RfcValidation, EmailLexer) {
    (RfcValidation::new(), EmailLexer::new())
}

#[test]
fn testValidEmails() {
    for row in provider("Validation/RFCValidationDomainPartTest::getValidEmails") {
        let email = bytes(&row[0]);
        let (mut validator, mut lexer) = set_up();
        assert!(validator.is_valid(&email, &mut lexer), "{email:?}");
    }
}

#[test]
fn testInvalidEmails() {
    for row in provider("Validation/RFCValidationDomainPartTest::getInvalidEmails") {
        let email = bytes(&row[0]);
        let (mut validator, mut lexer) = set_up();
        assert!(!validator.is_valid(&email, &mut lexer), "{email:?}");
    }
}

#[test]
fn testInvalidEmailsWithErrorsCheck() {
    for row in provider("Validation/RFCValidationDomainPartTest::getInvalidEmailsWithErrors") {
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

#[test]
fn testValidEmailsWithWarningsCheck() {
    for row in provider("Validation/RFCValidationDomainPartTest::getValidEmailsWithWarnings") {
        let (expected_warnings, email) = (row[0].as_array().unwrap(), bytes(&row[1]));
        let (mut validator, mut lexer) = set_up();
        assert!(validator.is_valid(&email, &mut lexer), "{email:?}");
        let warnings = validator.get_warnings();
        assert_eq!(expected_warnings.len(), warnings.len(), "{email:?}");
        for (_, warning) in warnings.iter() {
            // assertArrayHasKey($warning->code(), $expectedWarnings)
            assert!(
                usize::try_from(warning.code()).is_ok_and(|key| key < expected_warnings.len()),
                "{email:?}"
            );
        }
    }
}
