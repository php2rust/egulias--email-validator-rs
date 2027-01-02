//! Validation of a Message-ID (RFC 5322 msg-id).
//!
//! Upstream: egulias/email-validator src/Validation/MessageIDValidation.php

use crate::email_lexer::EmailLexer;
use crate::message_id_parser::MessageIdParser;
use crate::php::Warnings;
use crate::result::{EmailResult, InvalidEmail, Reason};
use crate::validation::EmailValidation;

/// `MessageIDValidation`: the syntax of a Message-ID, as in the header of an
/// email.
#[derive(Debug, Default, Clone)]
pub struct MessageIdValidation {
    warnings: Warnings,
    error: Option<InvalidEmail>,
}

impl MessageIdValidation {
    /// `new MessageIDValidation()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmailValidation for MessageIdValidation {
    fn is_valid(&mut self, email: &[u8], lexer: &mut EmailLexer) -> bool {
        let mut parser = MessageIdParser::new(lexer);
        match parser.parse(email) {
            Ok(result) => {
                self.warnings = parser.get_warnings().clone();
                if let EmailResult::Invalid(invalid) = result {
                    self.error = Some(invalid);
                    return false;
                }
            }
            Err(message) => {
                self.error = Some(InvalidEmail::new(Reason::ExceptionFound(message), ""));
                return false;
            }
        }

        true
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.error.clone()
    }

    fn get_warnings(&self) -> Warnings {
        self.warnings.clone()
    }
}
