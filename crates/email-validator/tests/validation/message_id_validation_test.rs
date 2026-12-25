//! Port of `MessageIDValidationTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/MessageIDValidationTest.php

use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::validation::{EmailValidation, MessageIdValidation};

use crate::common::{bytes, provider};

#[test]
fn testValidMessageIDs() {
    for row in provider("Validation/MessageIDValidationTest::validMessageIDs") {
        let message_id = bytes(&row[0]);
        let mut validator = MessageIdValidation::new();
        assert!(
            validator.is_valid(&message_id, &mut EmailLexer::new()),
            "{message_id:?}"
        );
    }
}

#[test]
fn testInvalidMessageIDs() {
    for row in provider("Validation/MessageIDValidationTest::invalidMessageIDs") {
        let message_id = bytes(&row[0]);
        let mut validator = MessageIdValidation::new();
        assert!(
            !validator.is_valid(&message_id, &mut EmailLexer::new()),
            "{message_id:?}"
        );
    }
}
