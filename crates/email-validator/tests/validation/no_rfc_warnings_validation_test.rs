//! Port of `NoRFCWarningsValidationTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/NoRFCWarningsValidationTest.php

use php2rs_egulias_email_validator::validation::{EmailValidation, NoRfcWarningsValidation};
use php2rs_egulias_email_validator::{EmailLexer, Reason};

use crate::common::{bytes, provider};

#[test]
fn testInvalidEmailIsInvalid() {
    let mut validation = NoRfcWarningsValidation::new();

    assert!(!validation.is_valid(b"non-email-string", &mut EmailLexer::new()));
    assert_eq!(
        Reason::NoDomainPart,
        validation.get_error().unwrap().reason()
    );
}

#[test]
fn testEmailWithWarningsIsInvalid() {
    for row in provider("Validation/NoRFCWarningsValidationTest::getEmailsWithWarnings") {
        let email = bytes(&row[0]);
        let mut validation = NoRfcWarningsValidation::new();

        assert!(
            !validation.is_valid(&email, &mut EmailLexer::new()),
            "{email:?}"
        );
        assert_eq!(
            Reason::RfcWarnings,
            validation.get_error().unwrap().reason(),
            "{email:?}"
        );
    }
}

#[test]
fn testEmailWithoutWarningsIsValid() {
    for row in provider("Validation/NoRFCWarningsValidationTest::getValidEmailsWithoutWarnings") {
        let email = bytes(&row[0]);
        let mut validation = NoRfcWarningsValidation::new();

        assert!(validation.is_valid(b"example@example.com", &mut EmailLexer::new()));
        assert!(
            validation.is_valid(&email, &mut EmailLexer::new()),
            "{email:?}"
        );
        assert_eq!(None, validation.get_error());
    }
}
