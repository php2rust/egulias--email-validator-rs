//! Port of `SpoofCheckValidationTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/Extra/SpoofCheckValidationTest.php

use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::validation::{EmailValidation, SpoofCheckValidation};

use crate::common::{bytes, provider};

#[test]
fn testUTF8EmailAreValid() {
    for row in provider("Validation/Extra/SpoofCheckValidationTest::validUTF8EmailsProvider") {
        let email = bytes(&row[0]);
        let mut validation = SpoofCheckValidation::new();
        assert!(
            validation.is_valid(&email, &mut EmailLexer::new()),
            "{email:?}"
        );
    }
}

#[test]
fn testEmailWithSpoofsIsInvalid() {
    let mut validation = SpoofCheckValidation::new();
    let email = ["Кириллица", "latin漢字", "ひらがな", "カタカナ"].concat();
    assert!(!validation.is_valid(email.as_bytes(), &mut EmailLexer::new()));
}
